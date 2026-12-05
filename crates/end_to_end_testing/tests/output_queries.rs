mod fake_compositor;

use std::any::Any;
use std::sync::Weak;

use openlde_end_to_end_testing::TestClient;

use crate::fake_compositor::FakeCompositor;

fn alive_count(registry_states: &[Weak<dyn Any + Send + Sync>]) -> usize {
    registry_states
        .iter()
        .filter(|registry_state| registry_state.upgrade().is_some())
        .count()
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
