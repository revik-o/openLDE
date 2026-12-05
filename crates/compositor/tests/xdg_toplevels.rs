mod support;

use std::error::Error;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use openlde_compositor::ToplevelSnapshot;
use openlde_end_to_end_testing::{Colour, TestClient, TestWindow, WindowRequest};
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_registry::{Event as RegistryEvent, WlRegistry};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_surface::{Event as ShellSurfaceEvent, XdgSurface};
use wayland_protocols::xdg::shell::client::xdg_toplevel::{Event as ToplevelEvent, XdgToplevel};
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

use support::start_compositor;

type Description<Text> = (Text, Text, bool, (i32, i32));

const FILES: Description<&str> = ("Files", "org.openlde.Files", true, (320, 200));
const TERMINAL: Description<&str> = ("Terminal", "org.openlde.Terminal", true, (240, 160));

const HIGHEST_SHELL_VERSION: u32 = 6;

type ClientResult<Value> = Result<Value, Box<dyn Error>>;
type UncommittedToplevel = (EventQueue<ShellEvents>, ShellEvents, WlSurface, XdgToplevel);

#[derive(Default, Builder)]
struct ShellEvents {
    compositor: Option<WlCompositor>,
    shell: Option<XdgWmBase>,
    configures: usize,
    capabilities: Vec<Vec<u8>>,
}

impl Dispatch<WlRegistry, u32> for ShellEvents {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: RegistryEvent,
        highest_shell_version: &u32,
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let RegistryEvent::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => state.compositor = Some(registry.bind(name, 1, queue, ())),
                "xdg_wm_base" => {
                    state.shell =
                        Some(registry.bind(name, version.min(*highest_shell_version), queue, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<XdgSurface, ()> for ShellEvents {
    fn event(
        state: &mut Self,
        _surface: &XdgSurface,
        event: ShellSurfaceEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let ShellSurfaceEvent::Configure { .. } = event {
            state.configures += 1;
        }
    }
}

impl Dispatch<XdgToplevel, ()> for ShellEvents {
    fn event(
        state: &mut Self,
        _toplevel: &XdgToplevel,
        event: ToplevelEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let ToplevelEvent::WmCapabilities { capabilities } = event {
            state.capabilities.push(capabilities);
        }
    }
}

delegate_noop!(ShellEvents: ignore WlCompositor);
delegate_noop!(ShellEvents: ignore WlSurface);
delegate_noop!(ShellEvents: ignore XdgWmBase);

fn create_uncommitted_toplevel(socket_path: &Path) -> ClientResult<UncommittedToplevel> {
    let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
    let mut queue = connection.new_event_queue::<ShellEvents>();
    let handle = queue.handle();
    let _registry = connection
        .display()
        .get_registry(&handle, HIGHEST_SHELL_VERSION);
    let mut events = ShellEvents::default();
    queue.roundtrip(&mut events)?;
    let compositor = events.compositor.as_ref().ok_or("no wl_compositor")?;
    let shell = events.shell.as_ref().ok_or("no xdg_wm_base")?;
    let surface = compositor.create_surface(&handle, ());
    let shell_surface = shell.get_xdg_surface(&surface, &handle, ());
    let toplevel = shell_surface.get_toplevel(&handle, ());
    Ok((queue, events, surface, toplevel))
}

fn configures_around_first_commit(
    name: &str,
    request: fn(&XdgToplevel),
) -> ClientResult<(usize, usize)> {
    let running = start_compositor(name).map_err(|error| format!("{error:?}"))?;
    let (mut queue, mut events, surface, toplevel) =
        create_uncommitted_toplevel(running.socket_path())?;
    request(&toplevel);
    queue.roundtrip(&mut events)?;
    let before_commit = events.configures;
    surface.commit();
    queue.roundtrip(&mut events)?;
    running.stop().map_err(|error| format!("{error:?}"))?;
    Ok((before_commit, events.configures))
}

fn window_request((title, application_identifier, _, size): Description<&str>) -> WindowRequest {
    let (width, height) = size;
    WindowRequest::builder()
        .title(title)
        .application_identifier(application_identifier)
        .width(width.unsigned_abs())
        .height(height.unsigned_abs())
        .colour(Colour::opaque(12, 34, 56))
        .build()
}

fn describe(snapshots: &[ToplevelSnapshot]) -> Vec<Description<&str>> {
    let mut descriptions: Vec<_> = snapshots
        .iter()
        .map(|snapshot| {
            (
                snapshot.title(),
                snapshot.application_identifier(),
                snapshot.is_mapped(),
                snapshot.size(),
            )
        })
        .collect();
    descriptions.sort_unstable();
    descriptions
}

#[test]
fn initial_configure_is_sent_before_first_buffer() {
    let running = start_compositor("configure").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");

    let opened = client.open_window(&window_request(FILES));

    assert!(
        opened
            .as_ref()
            .is_ok_and(|window| window.latest_configure_size().is_some()),
        "a toplevel that committed no buffer must receive its first configure: {opened:?}"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn toplevel_maps_after_first_buffer() {
    let running = start_compositor("map").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");

    let opened = client.open_window(&window_request(FILES));
    let snapshots = running.toplevel_snapshots().expect("read snapshots");

    assert_eq!(
        describe(&snapshots),
        [FILES],
        "the toplevel must be mapped with its title, identifier and buffer size: {opened:?}"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn toplevel_unmaps_when_destroyed() {
    let running = start_compositor("unmap").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let destroyed = client.open_window(&window_request(FILES));
    let kept = client.open_window(&window_request(TERMINAL));
    let before = running.toplevel_snapshots().expect("read snapshots");
    assert_eq!(
        describe(&before),
        [FILES, TERMINAL],
        "both toplevels must be mapped before one is destroyed: {destroyed:?}, {kept:?}"
    );

    drop::<Option<TestWindow>>(destroyed.ok());
    client
        .global_interfaces()
        .expect("compositor processes the destruction");
    let after = running.toplevel_snapshots().expect("read snapshots");

    assert_eq!(
        describe(&after),
        [TERMINAL],
        "only the destroyed toplevel must disappear"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn maximize_before_first_commit_waits_for_the_initial_configure() {
    let configures = configures_around_first_commit("early-maximize", XdgToplevel::set_maximized)
        .expect("run the client");

    assert_eq!(
        configures,
        (0, 1),
        "(configures before the first commit, after it) for set_maximized"
    );
}

#[test]
fn fullscreen_before_first_commit_waits_for_the_initial_configure() {
    let configures = configures_around_first_commit("early-fullscreen", |toplevel| {
        toplevel.set_fullscreen(None);
    })
    .expect("run the client");

    assert_eq!(
        configures,
        (0, 1),
        "(configures before the first commit, after it) for set_fullscreen"
    );
}

#[test]
fn initial_configure_advertises_no_unimplemented_capabilities() {
    let running = start_compositor("capabilities").expect("start headless compositor");
    let (mut queue, mut events, surface, _toplevel) =
        create_uncommitted_toplevel(running.socket_path()).expect("create toplevel");

    surface.commit();
    queue
        .roundtrip(&mut events)
        .expect("read the initial configure");

    assert_eq!(
        events.capabilities,
        [Vec::<u8>::new()],
        "wm_capabilities must be sent once and list nothing, as no capability is implemented"
    );
    running.stop().expect("stop compositor");
}
