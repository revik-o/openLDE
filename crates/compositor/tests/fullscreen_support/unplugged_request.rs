use std::os::unix::net::UnixStream;

use openlde_window_management::OutputIdentifier;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_output::{Event as OutputEvent, WlOutput};
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::{
    Event as ToplevelEvent, State as ToplevelState, XdgToplevel,
};
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

use crate::output_hotplug_support::records::output;
use crate::registry_support::GlobalNames;
use crate::screens_support::start_with_outputs;
use crate::toplevel_support::create_toplevel;

const NAMED_OUTPUT_VERSION: u32 = 4;
const REQUESTED_OUTPUT: (u64, &str) = (2, "TEST-2");

type InitialConfigure = ((i32, i32), bool);

#[derive(Default)]
struct RequestEvents {
    requested_name: Option<String>,
    initial_configure: Option<InitialConfigure>,
}

impl Dispatch<WlOutput, ()> for RequestEvents {
    fn event(
        received: &mut Self,
        _proxy: &WlOutput,
        event: OutputEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let OutputEvent::Name { name } = event {
            received.requested_name = Some(name);
        }
    }
}

impl Dispatch<XdgToplevel, ()> for RequestEvents {
    fn event(
        received: &mut Self,
        _proxy: &XdgToplevel,
        event: ToplevelEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let ToplevelEvent::Configure {
            width,
            height,
            states,
        } = event
        else {
            return;
        };
        let fullscreen = u32::from(ToplevelState::Fullscreen).to_ne_bytes();
        let asked = states.as_chunks::<4>().0.contains(&fullscreen);
        received
            .initial_configure
            .get_or_insert(((width, height), asked));
    }
}

delegate_noop!(RequestEvents: ignore WlCompositor);
delegate_noop!(RequestEvents: ignore WlShm);
delegate_noop!(RequestEvents: ignore WlSurface);
delegate_noop!(RequestEvents: ignore XdgWmBase);
delegate_noop!(RequestEvents: ignore XdgSurface);

pub fn initial_configure_after_unplugging(sizes: [(u32, u32); 2]) -> Option<InitialConfigure> {
    let records = (1..)
        .zip(sizes)
        .map(|(number, size)| output(number, size))
        .collect();
    let running = start_with_outputs("fullscreen-unplugged", records).ok()?;
    let stream = UnixStream::connect(running.socket_path()).ok()?;
    let connection = Connection::from_socket(stream).ok()?;
    let mut queue = connection.new_event_queue::<RequestEvents>();
    let objects = create_toplevel(&connection, &queue).ok()?;
    let second: WlOutput =
        GlobalNames::collect(&connection)?.bind(&queue.handle(), NAMED_OUTPUT_VERSION)?;
    let (identifier, name) = REQUESTED_OUTPUT;
    let mut events = RequestEvents::default();
    queue.roundtrip(&mut events).ok()?;
    events
        .requested_name
        .as_ref()
        .filter(|&requested| requested == name)?;
    objects.toplevel.set_fullscreen(Some(&second));
    queue.roundtrip(&mut events).ok()?;
    running
        .disconnect_output(OutputIdentifier::new(identifier))
        .ok()?;
    objects.surface.commit();
    queue.roundtrip(&mut events).ok()?;
    events.initial_configure
}
