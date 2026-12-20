use std::fs::File;
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use bon::Builder;
use tempfile::tempfile_in;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_output::WlOutput;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::{Connection, EventQueue};
use wayland_protocols::ext::image_capture_source::v1::client::ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1;
use wayland_protocols::ext::image_copy_capture::v1::client::{
    ext_image_copy_capture_frame_v1::ExtImageCopyCaptureFrameV1,
    ext_image_copy_capture_manager_v1::{ExtImageCopyCaptureManagerV1, Options},
    ext_image_copy_capture_session_v1::ExtImageCopyCaptureSessionV1,
};

use super::events::CaptureEvents;
use super::pixels::PADDING_SENTINEL;
use super::{BufferShape, ClientResult, Constraints, Finish, FrameOutcome};
use crate::registry_support::GlobalNames;

const ATTEMPTS: u32 = 200;
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const BYTES_PER_PIXEL: u32 = 4;

type Request = (File, WlBuffer, ExtImageCopyCaptureFrameV1);

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct CaptureClient {
    queue: EventQueue<CaptureEvents>,
    events: CaptureEvents,
    shared_memory: WlShm,
    sessions: Vec<ExtImageCopyCaptureSessionV1>,
}

impl CaptureClient {
    pub fn connect(socket_path: &Path) -> ClientResult<Self> {
        Self::connect_sessions(socket_path, (0, 1))
    }

    pub fn connect_to_output(socket_path: &Path, output_index: usize) -> ClientResult<Self> {
        Self::connect_sessions(socket_path, (output_index, 1))
    }

    pub fn connect_painting_cursors(socket_path: &Path) -> ClientResult<Self> {
        Self::connect_with_options(socket_path, (0, 1), Options::PaintCursors)
    }

    pub fn connect_sessions(socket_path: &Path, sessions: (usize, usize)) -> ClientResult<Self> {
        Self::connect_with_options(socket_path, sessions, Options::empty())
    }

    fn connect_with_options(
        socket_path: &Path,
        (output_index, session_count): (usize, usize),
        options: Options,
    ) -> ClientResult<Self> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let queue = connection.new_event_queue::<CaptureEvents>();
        let handle = queue.handle();
        let globals = GlobalNames::collect(&connection).ok_or("no registry")?;
        let output: WlOutput = globals
            .bind_nth(&handle, (1, output_index))
            .ok_or("no wl_output global")?;
        let shared_memory = globals.bind(&handle, 1).ok_or("no wl_shm global")?;
        let sources: ExtOutputImageCaptureSourceManagerV1 = globals
            .bind(&handle, 1)
            .ok_or("no ext_output_image_capture_source_manager_v1 global")?;
        let copier: ExtImageCopyCaptureManagerV1 = globals
            .bind(&handle, 1)
            .ok_or("no ext_image_copy_capture_manager_v1 global")?;
        let sessions = (0..session_count)
            .map(|_| {
                let source = sources.create_source(&output, &handle, ());
                copier.create_session(&source, options, &handle, ())
            })
            .collect();
        let events = CaptureEvents::builder()
            .constraints(Constraints::default())
            .constraints_complete(false)
            .build();
        let mut client = Self::builder()
            .queue(queue)
            .events(events)
            .shared_memory(shared_memory)
            .sessions(sessions)
            .build();
        client.await_constraints()?;
        Ok(client)
    }

    pub fn constraints(&self) -> &Constraints {
        &self.events.constraints
    }

    pub fn capture(&mut self, shape: BufferShape) -> ClientResult<FrameOutcome> {
        self.capture_together(shape)?
            .into_iter()
            .next()
            .ok_or_else(|| "the client has no session".into())
    }

    pub fn capture_together(&mut self, shape: BufferShape) -> ClientResult<Vec<FrameOutcome>> {
        self.events.finishes.clear();
        self.events.damage.clear();
        let requests = self
            .sessions
            .iter()
            .enumerate()
            .map(|placed| self.request_frame(placed, shape))
            .collect::<ClientResult<Vec<Request>>>()?;
        requests.iter().for_each(|(_, _, frame)| frame.capture());
        let finished = self.await_finishes(requests.len());
        let outcomes = requests
            .iter()
            .enumerate()
            .map(|(slot, (backing, _, _))| self.outcome_of((slot, backing), shape))
            .collect();
        requests.iter().for_each(|(_, buffer, frame)| {
            frame.destroy();
            buffer.destroy();
        });
        finished?;
        outcomes
    }

    fn request_frame(
        &self,
        (slot, session): (usize, &ExtImageCopyCaptureSessionV1),
        shape: BufferShape,
    ) -> ClientResult<Request> {
        let stride = stride_of(shape);
        let length = stride * shape.height;
        let backing = tempfile_in(env!("CARGO_TARGET_TMPDIR"))?;
        backing.set_len(u64::from(length))?;
        backing.write_all_at(&vec![PADDING_SENTINEL; usize::try_from(length)?], 0)?;
        let buffer = self.create_buffer(&backing, shape)?;
        let frame = session.create_frame(&self.queue.handle(), slot);
        frame.attach_buffer(&buffer);
        frame.damage_buffer(
            0,
            0,
            i32::try_from(shape.width)?,
            i32::try_from(shape.height)?,
        );
        Ok((backing, buffer, frame))
    }

    fn outcome_of(
        &mut self,
        (slot, backing): (usize, &File),
        shape: BufferShape,
    ) -> ClientResult<FrameOutcome> {
        match self.events.finishes.remove(&slot) {
            Some(Finish::Ready) => {
                let damage = self.events.damage.remove(&slot).unwrap_or_default();
                Ok(FrameOutcome::Ready(
                    read_all(backing, stride_of(shape) * shape.height)?,
                    damage,
                ))
            }
            Some(Finish::Failed(reason)) => Ok(FrameOutcome::Failed(reason)),
            None => Err("the frame was neither ready nor failed".into()),
        }
    }

    fn create_buffer(&self, backing: &File, shape: BufferShape) -> ClientResult<WlBuffer> {
        let handle = self.queue.handle();
        let width = i32::try_from(shape.width)?;
        let height = i32::try_from(shape.height)?;
        let stride = i32::try_from(stride_of(shape))?;
        let pool = self
            .shared_memory
            .create_pool(backing.as_fd(), stride * height, &handle, ());
        let buffer = pool.create_buffer(0, width, height, stride, shape.format, &handle, ());
        pool.destroy();
        Ok(buffer)
    }

    fn await_constraints(&mut self) -> ClientResult<()> {
        for _attempt in 0..ATTEMPTS {
            self.queue.roundtrip(&mut self.events)?;
            if self.events.constraints_complete {
                return Ok(());
            }
            sleep(POLL_INTERVAL);
        }
        Err("the session never sent its buffer constraints".into())
    }

    fn await_finishes(&mut self, count: usize) -> ClientResult<()> {
        for _attempt in 0..ATTEMPTS {
            self.queue.roundtrip(&mut self.events)?;
            if self.events.finishes.len() == count {
                return Ok(());
            }
            sleep(POLL_INTERVAL);
        }
        Err("a frame was neither ready nor failed".into())
    }
}

fn stride_of(shape: BufferShape) -> u32 {
    shape.width * BYTES_PER_PIXEL + shape.row_padding
}

fn read_all(backing: &File, length: u32) -> ClientResult<Vec<u8>> {
    let mut bytes = vec![0; usize::try_from(length)?];
    backing.read_exact_at(&mut bytes, 0)?;
    Ok(bytes)
}
