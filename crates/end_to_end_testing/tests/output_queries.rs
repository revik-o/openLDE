mod fake_compositor;

use std::iter::repeat_with;
use std::sync::mpsc::channel;
use std::thread::spawn;
use std::time::{Duration, Instant};

use openlde_end_to_end_testing::{
    Colour, SharedMemoryBuffer, SurfaceSession, TestClient, TestClientError,
};

use crate::fake_compositor::FakeCompositor;
use crate::fake_compositor::alive_count::alive_count;

const CONCURRENT_BOUND: Duration = Duration::from_secs(5);
const CONCURRENT_ROUNDS: usize = 300;

fn repeated_within_bound(
    mut work: impl FnMut() -> Result<(), TestClientError> + Send + 'static,
) -> impl FnOnce() -> bool {
    let (finished, outcome) = channel();
    let deadline = Instant::now() + CONCURRENT_BOUND;
    spawn(move || {
        let rounds: Result<(), _> = repeat_with(&mut work).take(CONCURRENT_ROUNDS).collect();
        finished.send(rounds.is_ok())
    });
    move || outcome.recv_timeout(deadline.saturating_duration_since(Instant::now())) == Ok(true)
}

#[test]
fn session_outliving_its_client_releases_the_registry() {
    let compositor = FakeCompositor::start("t1076-session").expect("start compositor");
    let client = TestClient::connect(compositor.socket_path()).expect("connect client");
    client.outputs().expect("query outputs");
    let mut session = client.surface_session().expect("bind surface session");
    let registry_states = client.registry_states();
    assert!(
        alive_count(&registry_states) > 0,
        "the test hook must observe the registry state while the client is alive"
    );

    drop(client);
    compositor
        .connect_second_output()
        .expect("connect second output");
    session.roundtrip().expect("roundtrip session");
    drop(session);

    assert_eq!(
        alive_count(&registry_states),
        0,
        "no registry state may survive the client and its session"
    );
}

#[test]
fn registries_from_global_interfaces_and_sessions_are_released_after_hotplug() {
    let compositor = FakeCompositor::start("t1076-hotplug").expect("start compositor");
    let client = TestClient::connect(compositor.socket_path()).expect("connect client");
    client.global_interfaces().expect("list Wayland globals");
    drop(client.surface_session().expect("bind surface session"));
    compositor
        .connect_second_output()
        .expect("connect second output");
    client.outputs().expect("query outputs");
    let registry_states = client.registry_states();
    assert!(
        alive_count(&registry_states) > 0,
        "the test hook must observe the registry states while the client is alive"
    );

    drop(client);

    assert_eq!(
        alive_count(&registry_states),
        0,
        "no registry state may survive the client"
    );
}

#[test]
fn dropped_session_with_pending_events_releases_its_queue() {
    let compositor = FakeCompositor::start("t1079-pending").expect("start compositor");
    let client = TestClient::connect(compositor.socket_path()).expect("connect client");
    client.global_interfaces().expect("list Wayland globals");
    let states_without_sessions = client.registry_states().len();
    let session_with_read_events = client.surface_session().expect("bind first session");
    client
        .global_interfaces()
        .expect("read the first session's events into its queue");
    let session_with_unread_events = client.surface_session().expect("bind second session");
    let states = client.registry_states();
    assert!(
        states.len() >= states_without_sessions + 2,
        "the test hook must also observe the state held by the object queue of each session"
    );

    drop(session_with_read_events);
    drop(session_with_unread_events);
    client
        .global_interfaces()
        .expect("read the events that arrive after the sessions were dropped");
    drop(client);

    assert_eq!(
        alive_count(&states),
        0,
        "no queue of a dropped session may stay alive after the client disconnects"
    );
}

#[test]
fn session_roundtrip_and_output_query_on_two_threads_both_finish() {
    let compositor = FakeCompositor::start("t1075-roundtrip").expect("start compositor");
    let client = TestClient::connect(compositor.socket_path()).expect("connect client");
    let mut session = client.surface_session().expect("bind surface session");

    let roundtrips = repeated_within_bound(move || session.roundtrip());
    let queries = repeated_within_bound(move || client.outputs().map(drop));

    assert_eq!(
        (roundtrips(), queries()),
        (true, true),
        "(session roundtrips, output queries) must both succeed within 5 s"
    );
}

#[test]
fn session_dropped_during_a_query_on_another_thread_lets_the_query_finish() {
    let compositor = FakeCompositor::start("t1075-drop").expect("start compositor");
    let client = TestClient::connect(compositor.socket_path()).expect("connect client");
    let sessions: Vec<SurfaceSession> = repeat_with(|| client.surface_session())
        .take(CONCURRENT_ROUNDS)
        .collect::<Result<_, _>>()
        .expect("bind surface sessions");

    let _drops = spawn(move || sessions.into_iter().for_each(drop));
    let queries = repeated_within_bound(move || client.global_interfaces().map(drop));

    assert!(
        queries(),
        "the queries must succeed within 5 s while sessions are dropped on another thread"
    );
}

#[test]
fn output_update_during_a_query_leaves_no_queue_alive() {
    let compositor = FakeCompositor::start("t1082-output").expect("start compositor");
    let client = TestClient::connect(compositor.socket_path()).expect("connect client");
    client.global_interfaces().expect("list Wayland globals");
    let states_before_query = client.registry_states().len();

    client.outputs().expect("query outputs");
    compositor.update_outputs().expect("update outputs");
    client
        .global_interfaces()
        .expect("read the output updates that cross and follow the release");
    let states = client.registry_states();
    assert!(
        states.len() > states_before_query,
        "the test hook must observe the objects of the output query"
    );
    drop(client);

    assert_eq!(
        alive_count(&states),
        0,
        "no queue of an output query may stay alive after an output update"
    );
}

#[test]
fn buffer_release_after_session_teardown_leaves_no_queue_alive() {
    let compositor = FakeCompositor::start("t1082-release").expect("start compositor");
    let client = TestClient::connect(compositor.socket_path()).expect("connect client");
    let mut session = client.surface_session().expect("bind surface session");
    let states_before_commit = client.registry_states().len();
    let buffer = SharedMemoryBuffer::builder()
        .width(4)
        .height(4)
        .colour(Colour::opaque(1, 2, 3))
        .build()
        .expect("create buffer");
    let surface = session.create_surface();
    session
        .commit_buffer(&surface, &buffer)
        .expect("commit buffer");
    session.roundtrip().expect("roundtrip session");
    let states = client.registry_states();
    assert!(
        states.len() > states_before_commit,
        "the test hook must observe the committed buffer"
    );

    drop(session);
    compositor.release_buffers().expect("release buffers");
    client
        .global_interfaces()
        .expect("read the release that follows the session teardown");
    drop(client);

    assert_eq!(
        alive_count(&states),
        0,
        "no queue of a dropped session may stay alive after a late buffer release"
    );
}
