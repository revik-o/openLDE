mod buffer_support;
mod registry_support;
mod remap_client_support;
mod shell_events_support;
mod support;
mod temporary_compositor;
mod temporary_compositor_stop;
mod toplevel_support;

use std::error::Error;

use openlde_compositor::{CompositorError, RunningCompositor, ToplevelSnapshot};
use openlde_end_to_end_testing::{Colour, TestClient, TestWindow, WindowRequest};
use wayland_protocols::xdg::shell::client::xdg_toplevel::{WmCapabilities, XdgToplevel};

use remap_client_support::RemapClient;
use shell_events_support::create_uncommitted_toplevel;
use support::start_compositor;

type Description<Text> = (Text, Text, bool, (i32, i32));

const FILES: Description<&str> = ("Files", "org.openlde.Files", true, (320, 200));
const TERMINAL: Description<&str> = ("Terminal", "org.openlde.Terminal", true, (240, 160));
const HIDDEN_SIZE: (i32, i32) = (200, 120);
const REPLACEMENT_SIZE: (i32, i32) = (160, 96);

type ClientResult<Value> = Result<Value, Box<dyn Error>>;
type Shown = (Vec<(bool, (i32, i32))>, Vec<String>);

fn configures_around_first_commit(
    name: &str,
    request: fn(&XdgToplevel),
) -> ClientResult<(usize, usize)> {
    let running = start_compositor(name).map_err(|error| format!("{error:?}"))?;
    let (mut queue, mut events, surface, toplevel) =
        create_uncommitted_toplevel(running.socket_path())?;
    request(&toplevel);
    queue.roundtrip(&mut events)?;
    let before_commit = events.configures.len();
    surface.commit();
    queue.roundtrip(&mut events)?;
    running.stop().map_err(|error| format!("{error:?}"))?;
    Ok((before_commit, events.configures.len()))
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

fn shown(running: &RunningCompositor) -> Result<Shown, CompositorError> {
    let toplevels = running
        .toplevel_snapshots()?
        .iter()
        .map(|snapshot| (snapshot.is_mapped(), snapshot.size()))
        .collect();
    let listed = running
        .window_list_snapshot()?
        .into_iter()
        .map(|record| record.title)
        .collect();
    Ok((toplevels, listed))
}

fn mapped(title: &str, size: (i32, i32)) -> Shown {
    (vec![(true, size)], vec![title.to_owned()])
}

fn unmapped() -> Shown {
    (vec![(false, (0, 0))], Vec::new())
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
#[ignore = "T-1033: failing until implemented"]
fn initial_configure_advertises_no_unimplemented_capabilities() {
    let running = start_compositor("capabilities").expect("start headless compositor");
    let (mut queue, mut events, surface, _toplevel) =
        create_uncommitted_toplevel(running.socket_path()).expect("create toplevel");

    surface.commit();
    queue
        .roundtrip(&mut events)
        .expect("read the initial configure");
    let listed: Vec<Vec<u32>> = events
        .capabilities
        .iter()
        .map(|bytes| {
            let mut capabilities: Vec<u32> = bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|chunk| u32::from_ne_bytes(*chunk))
                .collect();
            capabilities.sort_unstable();
            capabilities
        })
        .collect();

    assert_eq!(
        listed,
        [vec![
            u32::from(WmCapabilities::Maximize),
            u32::from(WmCapabilities::Fullscreen)
        ]],
        "wm_capabilities must be sent once and list exactly maximize and fullscreen, the implemented capabilities (ADR-0050)"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn null_buffer_unmaps_the_toplevel() {
    let running = start_compositor("null-buffer").expect("start headless compositor");
    let mut client = RemapClient::connect(running.socket_path(), "Hidden").expect("connect");
    client.map(HIDDEN_SIZE).expect("map the window");
    let before = shown(&running).expect("read the mapped window");

    client.unmap().expect("commit a null buffer");

    assert_eq!(
        (before, shown(&running).expect("read the unmapped window")),
        (mapped("Hidden", HIDDEN_SIZE), unmapped()),
        "(before, after) a null buffer: the toplevel must stay listed, report unmapped and leave the window list"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn a_null_buffer_commit_receives_no_configure() {
    let running = start_compositor("null-configure").expect("start headless compositor");
    let mut client = RemapClient::connect(running.socket_path(), "Hidden").expect("connect");
    client.map(HIDDEN_SIZE).expect("map the window");
    let before = client.configures();

    client.commit_null_buffer().expect("commit a null buffer");
    let unmapped = client.configures();
    client.commit().expect("commit without a buffer");

    assert_eq!(
        (unmapped, client.configures()),
        (before, before + 1),
        "(configures after the null-buffer commit, after the following empty commit)"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn unmapped_toplevel_maps_again_after_a_new_initial_configure() {
    let running = start_compositor("remap").expect("start headless compositor");
    let mut client = RemapClient::connect(running.socket_path(), "Hidden").expect("connect");
    client.map(HIDDEN_SIZE).expect("map the window");
    client.unmap().expect("commit a null buffer");
    let before = client.configures();

    client.set_title("Hidden");
    client.commit().expect("commit without a buffer");
    let configured = client.configures() > before;
    let answer = client.acknowledge_and_attach(HIDDEN_SIZE);

    assert_eq!(
        (configured, shown(&running).expect("read the window")),
        (true, mapped("Hidden", HIDDEN_SIZE)),
        "(a commit without a buffer received a configure, the window after the next buffer); attaching that buffer answered {answer:?}"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn recreated_toplevel_is_unmapped_until_its_own_first_buffer() {
    let running = start_compositor("recreate").expect("start headless compositor");
    let mut client = RemapClient::connect(running.socket_path(), "First").expect("connect");
    client.map(HIDDEN_SIZE).expect("map the first toplevel");

    client
        .recreate_toplevel("Second")
        .expect("replace the toplevel");
    let created = shown(&running).expect("read the new toplevel");
    let before = client.configures();
    client.commit().expect("commit without a buffer");
    let configured = client.configures() > before;
    let committed = shown(&running).expect("read after the initial commit");
    let answer = client.acknowledge_and_attach(REPLACEMENT_SIZE);

    assert_eq!(
        (
            created,
            configured,
            committed,
            shown(&running).expect("read the mapped toplevel")
        ),
        (
            unmapped(),
            true,
            unmapped(),
            mapped("Second", REPLACEMENT_SIZE)
        ),
        "(new toplevel, got an initial configure, after its initial commit, after its first buffer); attaching that buffer answered {answer:?}"
    );
    running.stop().expect("stop compositor");
}
