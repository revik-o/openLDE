use std::{
    error::Error,
    os::unix::net::UnixStream,
    path::Path,
    thread::sleep,
    time::{Duration, Instant},
};

use bon::Builder;
use wayland_client::protocol::{
    wl_buffer::WlBuffer,
    wl_compositor::WlCompositor,
    wl_output::WlOutput,
    wl_registry::{Event as RegistryEvent, WlRegistry},
    wl_shm::WlShm,
    wl_shm_pool::WlShmPool,
    wl_surface::{Event as SurfaceEvent, WlSurface},
};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};

use openlde_end_to_end_testing::OPEN_WINDOW_DEADLINE;
use wayland_protocols::xdg::shell::client::{
    xdg_surface::{Event as ShellSurfaceEvent, XdgSurface},
    xdg_toplevel::XdgToplevel,
    xdg_wm_base::XdgWmBase,
};

use crate::buffer_support::attach_buffer;

const COMPOSITOR_VERSION: u32 = 6;
const OUTPUT_VERSION: u32 = 4;
const WINDOW_SIZE: (i32, i32) = (320, 200);
const POLL_INTERVAL: Duration = Duration::from_millis(5);

pub const TITLE: &str = "Scaled";

type ClientResult<Value> = Result<Value, Box<dyn Error>>;
type MappedSurface = (EventQueue<SurfaceEvents>, SurfaceEvents);
type SurfaceState = (u32, bool, Option<i32>);

#[derive(Default, Builder)]
pub struct SurfaceEvents {
    compositor: Option<(WlCompositor, u32)>,
    shell: Option<XdgWmBase>,
    shared_memory: Option<WlShm>,
    output: Option<WlOutput>,
    #[builder(default)]
    entered: Vec<WlOutput>,
    preferred_scale: Option<i32>,
    configure_serial: Option<u32>,
}

impl Dispatch<WlRegistry, ()> for SurfaceEvents {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: RegistryEvent,
        _data: &(),
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        let RegistryEvent::Global {
            name,
            interface,
            version,
        } = event
        else {
            return;
        };
        match interface.as_str() {
            "wl_compositor" => {
                let bound = version.min(COMPOSITOR_VERSION);
                state.compositor = Some((registry.bind(name, bound, queue, ()), bound));
            }
            "wl_output" => {
                state.output = Some(registry.bind(name, version.min(OUTPUT_VERSION), queue, ()));
            }
            "wl_shm" => state.shared_memory = Some(registry.bind(name, 1, queue, ())),
            "xdg_wm_base" => state.shell = Some(registry.bind(name, 1, queue, ())),
            _ => {}
        }
    }
}

impl Dispatch<WlSurface, ()> for SurfaceEvents {
    fn event(
        state: &mut Self,
        _surface: &WlSurface,
        event: SurfaceEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        match event {
            SurfaceEvent::Enter { output } => state.entered.push(output),
            SurfaceEvent::Leave { output } => state.entered.retain(|entered| *entered != output),
            SurfaceEvent::PreferredBufferScale { factor } => state.preferred_scale = Some(factor),
            _ => {}
        }
    }
}

impl Dispatch<XdgSurface, ()> for SurfaceEvents {
    fn event(
        state: &mut Self,
        _surface: &XdgSurface,
        event: ShellSurfaceEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        let ShellSurfaceEvent::Configure { serial } = event else {
            return;
        };
        state.configure_serial = Some(serial);
    }
}

delegate_noop!(SurfaceEvents: ignore WlBuffer);
delegate_noop!(SurfaceEvents: ignore WlCompositor);
delegate_noop!(SurfaceEvents: ignore WlOutput);
delegate_noop!(SurfaceEvents: ignore WlShm);
delegate_noop!(SurfaceEvents: ignore WlShmPool);
delegate_noop!(SurfaceEvents: ignore XdgToplevel);
delegate_noop!(SurfaceEvents: ignore XdgWmBase);

pub fn map_window(socket_path: &Path) -> ClientResult<MappedSurface> {
    let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
    let mut queue = connection.new_event_queue::<SurfaceEvents>();
    let handle = queue.handle();
    let _registry = connection.display().get_registry(&handle, ());
    let mut events = SurfaceEvents::default();
    queue.roundtrip(&mut events)?;
    let (compositor, _) = events.compositor.as_ref().ok_or("no wl_compositor")?;
    let shell = events.shell.as_ref().ok_or("no xdg_wm_base")?;
    let surface = compositor.create_surface(&handle, ());
    let shell_surface = shell.get_xdg_surface(&surface, &handle, ());
    shell_surface
        .get_toplevel(&handle, ())
        .set_title(TITLE.to_owned());
    surface.commit();
    queue.roundtrip(&mut events)?;
    shell_surface.ack_configure(events.configure_serial.ok_or("no configure")?);
    let shared_memory = events.shared_memory.as_ref().ok_or("no wl_shm")?;
    attach_buffer((shared_memory, &surface), &handle, WINDOW_SIZE)?;
    surface.commit();
    queue.roundtrip(&mut events)?;
    Ok((queue, events))
}

pub fn refresh_preferred_scale((queue, events): &mut MappedSurface) -> ClientResult<Option<i32>> {
    queue.roundtrip(events)?;
    Ok(events.preferred_scale)
}

pub fn await_surface_state(surface: &mut MappedSurface) -> ClientResult<SurfaceState> {
    let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
    while surface.1.entered.is_empty() && Instant::now() < deadline {
        sleep(POLL_INTERVAL);
        refresh_preferred_scale(surface)?;
    }
    refresh_preferred_scale(surface)?;
    let events = &surface.1;
    let version = events
        .compositor
        .as_ref()
        .map_or(0, |(_, version)| *version);
    let entered_the_output = events.entered.iter().eq(events.output.iter());
    Ok((version, entered_the_output, events.preferred_scale))
}
