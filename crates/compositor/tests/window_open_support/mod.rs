use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use openlde_compositor::{CapturedFrame, Compositor, HeadlessOutput, RunningCompositor};
use openlde_end_to_end_testing::runtime_directory;
use openlde_window_management::Rectangle;
use tempfile::{TempDir, tempfile};
use wayland_client::protocol::{
    wl_buffer::WlBuffer,
    wl_compositor::WlCompositor,
    wl_shm::{Format, WlShm},
    wl_shm_pool::WlShmPool,
    wl_surface::WlSurface,
};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::{Event as ShellSurfaceEvent, XdgSurface},
    xdg_toplevel::XdgToplevel,
    xdg_wm_base::XdgWmBase,
};

use crate::registry_support::GlobalNames;

pub const OUTPUT_WIDTH: u32 = 640;
pub const OUTPUT_HEIGHT: u32 = 480;
pub const WINDOW_WIDTH: i32 = 160;
pub const WINDOW_HEIGHT: i32 = 100;
pub const WINDOW_COLOUR: [u8; 4] = [40, 180, 90, 255];

const BACKGROUND_COLOUR: [u8; 4] = [18, 22, 28, 255];

type ClientResult<Value> = Result<Value, Box<dyn Error>>;
type RunningDesktop = (RunningCompositor, TempDir);
type BackingBuffer = (File, WlShmPool, WlBuffer);

#[derive(Default)]
struct OpenClientEvents {
    configures: Vec<u32>,
}

impl Dispatch<XdgSurface, ()> for OpenClientEvents {
    fn event(
        state: &mut Self,
        _: &XdgSurface,
        event: ShellSurfaceEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let ShellSurfaceEvent::Configure { serial } = event else {
            return;
        };
        state.configures.push(serial);
    }
}

delegate_noop!(OpenClientEvents: ignore WlBuffer);
delegate_noop!(OpenClientEvents: ignore WlCompositor);
delegate_noop!(OpenClientEvents: ignore WlShm);
delegate_noop!(OpenClientEvents: ignore WlShmPool);
delegate_noop!(OpenClientEvents: ignore WlSurface);
delegate_noop!(OpenClientEvents: ignore XdgToplevel);
delegate_noop!(OpenClientEvents: ignore XdgWmBase);

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct PendingWindow {
    queue: EventQueue<OpenClientEvents>,
    events: OpenClientEvents,
    shared_memory: WlShm,
    surface: WlSurface,
    shell_surface: XdgSurface,
    _toplevel: XdgToplevel,
    backing: Option<BackingBuffer>,
}

impl PendingWindow {
    pub fn create(socket_path: &Path, application_identifier: &str) -> ClientResult<Self> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let globals = GlobalNames::collect(&connection).ok_or("no registry")?;
        let queue = connection.new_event_queue::<OpenClientEvents>();
        let handle = queue.handle();
        let compositor: WlCompositor = globals.bind(&handle, 1).ok_or("no wl_compositor")?;
        let shared_memory: WlShm = globals.bind(&handle, 1).ok_or("no wl_shm")?;
        let shell: XdgWmBase = globals.bind(&handle, 1).ok_or("no xdg_wm_base")?;
        let surface = compositor.create_surface(&handle, ());
        let shell_surface = shell.get_xdg_surface(&surface, &handle, ());
        let toplevel = shell_surface.get_toplevel(&handle, ());
        toplevel.set_app_id(application_identifier.to_owned());
        Ok(Self::builder()
            .queue(queue)
            .events(OpenClientEvents::default())
            .shared_memory(shared_memory)
            .surface(surface)
            .shell_surface(shell_surface)
            .toplevel(toplevel)
            .build())
    }

    pub fn configure_count(&self) -> usize {
        self.events.configures.len()
    }

    pub fn roundtrip(&mut self) -> ClientResult<()> {
        self.queue.roundtrip(&mut self.events)?;
        Ok(())
    }

    pub fn commit_initial(&mut self) -> ClientResult<Option<u32>> {
        self.surface.commit();
        self.roundtrip()?;
        Ok(self.events.configures.last().copied())
    }

    pub fn commit_first_buffer(&mut self, serial: u32, colour: [u8; 4]) -> ClientResult<()> {
        let handle = self.queue.handle();
        let (file, pool, buffer) = create_solid_buffer(&self.shared_memory, &handle, colour)?;
        self.shell_surface.ack_configure(serial);
        self.surface.attach(Some(&buffer), 0, 0);
        self.surface.damage(0, 0, WINDOW_WIDTH, WINDOW_HEIGHT);
        self.surface.commit();
        self.backing = Some((file, pool, buffer));
        self.roundtrip()
    }
}

pub fn start_headless_desktop() -> ClientResult<RunningDesktop> {
    let directory = runtime_directory("openlde-window-open-")?;
    let headless_output = HeadlessOutput::builder()
        .width(OUTPUT_WIDTH)
        .height(OUTPUT_HEIGHT)
        .scale(1.0)
        .build();
    let running = Compositor::builder()
        .headless_output(headless_output)
        .background_colour(BACKGROUND_COLOUR)
        .runtime_directory(directory.path().to_path_buf())
        .socket_name("wayland")
        .build()
        .start_headless()
        .map_err(|error| format!("{error:?}"))?;
    Ok((running, directory))
}

pub fn latest_window_geometry(running: &RunningCompositor) -> ClientResult<Rectangle> {
    let identifier = running
        .window_list_snapshot()
        .map_err(|error| format!("{error:?}"))?
        .last()
        .map(|record| record.identifier)
        .ok_or("no listed window")?;
    running
        .window_geometry(identifier)
        .map_err(|error| format!("{error:?}"))?
        .ok_or_else(|| "window has no geometry".into())
}

pub fn matching_pixels(frame: &CapturedFrame, area: Rectangle, colour: [u8; 4]) -> usize {
    let Ok(origin_x) = u32::try_from(area.x) else {
        return 0;
    };
    let Ok(origin_y) = u32::try_from(area.y) else {
        return 0;
    };
    let width = area.width.unsigned_abs();
    let height = area.height.unsigned_abs();
    (0..height)
        .flat_map(|row| (0..width).map(move |column| (origin_x + column, origin_y + row)))
        .filter(|&(column, row)| frame.pixel_at(column, row) == Some(colour))
        .count()
}

fn create_solid_buffer(
    shared_memory: &WlShm,
    handle: &QueueHandle<OpenClientEvents>,
    [red, green, blue, alpha]: [u8; 4],
) -> ClientResult<BackingBuffer> {
    let pixel_count = usize::try_from(WINDOW_WIDTH * WINDOW_HEIGHT)?;
    let stride = WINDOW_WIDTH * 4;
    let byte_length = stride * WINDOW_HEIGHT;
    let mut file = tempfile()?;
    file.write_all(&[blue, green, red, alpha].repeat(pixel_count))?;
    file.flush()?;
    let pool = shared_memory.create_pool(file.as_fd(), byte_length, handle, ());
    let buffer = pool.create_buffer(
        0,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        stride,
        Format::Argb8888,
        handle,
        (),
    );
    Ok((file, pool, buffer))
}
