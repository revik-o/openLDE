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
    ext_image_copy_capture_manager_v1::{ExtImageCopyCaptureManagerV1, Options},
    ext_image_copy_capture_session_v1::ExtImageCopyCaptureSessionV1,
};

use super::events::CaptureEvents;
use super::{BufferShape, ClientResult, Constraints, Finish, FrameOutcome};
use crate::registry_support::GlobalNames;

const ATTEMPTS: u32 = 200;
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const BYTES_PER_PIXEL: u32 = 4;

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct CaptureClient {
    queue: EventQueue<CaptureEvents>,
    events: CaptureEvents,
    shared_memory: WlShm,
    session: ExtImageCopyCaptureSessionV1,
}

impl CaptureClient {
    pub fn connect(socket_path: &Path) -> ClientResult<Self> {
        Self::connect_to_output(socket_path, 0)
    }

    pub fn connect_to_output(socket_path: &Path, output_index: usize) -> ClientResult<Self> {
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
        let source = sources.create_source(&output, &handle, ());
        let session = copier.create_session(&source, Options::empty(), &handle, ());
        let events = CaptureEvents::builder()
            .constraints(Constraints::default())
            .constraints_complete(false)
            .build();
        let mut client = Self::builder()
            .queue(queue)
            .events(events)
            .shared_memory(shared_memory)
            .session(session)
            .build();
        client.await_constraints()?;
        Ok(client)
    }

    pub fn constraints(&self) -> &Constraints {
        &self.events.constraints
    }

    pub fn capture(&mut self, shape: BufferShape) -> ClientResult<FrameOutcome> {
        let length = shape.width * shape.height * BYTES_PER_PIXEL;
        let backing = tempfile_in(env!("CARGO_TARGET_TMPDIR"))?;
        backing.set_len(u64::from(length))?;
        let buffer = self.create_buffer(&backing, shape)?;
        self.events.finish = None;
        let frame = self.session.create_frame(&self.queue.handle(), ());
        frame.attach_buffer(&buffer);
        frame.damage_buffer(
            0,
            0,
            i32::try_from(shape.width)?,
            i32::try_from(shape.height)?,
        );
        frame.capture();
        let finish = self.await_finish();
        frame.destroy();
        buffer.destroy();
        match finish? {
            Finish::Ready => Ok(FrameOutcome::Ready(read_all(&backing, length)?)),
            Finish::Failed(reason) => Ok(FrameOutcome::Failed(reason)),
        }
    }

    fn create_buffer(&self, backing: &File, shape: BufferShape) -> ClientResult<WlBuffer> {
        let handle = self.queue.handle();
        let width = i32::try_from(shape.width)?;
        let height = i32::try_from(shape.height)?;
        let stride = width * i32::try_from(BYTES_PER_PIXEL)?;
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

    fn await_finish(&mut self) -> ClientResult<Finish> {
        for _attempt in 0..ATTEMPTS {
            self.queue.roundtrip(&mut self.events)?;
            if let Some(finish) = self.events.finish.take() {
                return Ok(finish);
            }
            sleep(POLL_INTERVAL);
        }
        Err("the frame was neither ready nor failed".into())
    }
}

fn read_all(backing: &File, length: u32) -> ClientResult<Vec<u8>> {
    let mut bytes = vec![0; usize::try_from(length)?];
    backing.read_exact_at(&mut bytes, 0)?;
    Ok(bytes)
}
