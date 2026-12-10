mod fake_compositor;

use std::io::ErrorKind;
use std::sync::mpsc::{TryRecvError, channel};
use std::thread::{sleep, spawn};
use std::time::Duration;

use openlde_end_to_end_testing::{
    Colour, OPEN_WINDOW_DEADLINE, TestClient, TestClientError, WindowRequest,
};

use crate::fake_compositor::FakeCompositor;

const BLOCKING_HEAD_START: Duration = Duration::from_millis(200);
const OPEN_WINDOW_MARGIN: Duration = Duration::from_millis(500);

fn open_window_error_kind(client: &mut TestClient) -> Option<ErrorKind> {
    let request = WindowRequest::builder()
        .title("Unanswered window")
        .application_identifier("openlde.unanswered_window")
        .width(16)
        .height(16)
        .colour(Colour::opaque(1, 2, 3))
        .build();
    match client.open_window(&request) {
        Err(TestClientError::InputOutput(error)) => Some(error.kind()),
        _ => None,
    }
}

#[test]
fn open_window_times_out_while_another_queue_is_blocked() {
    let compositor = FakeCompositor::start("t1075-silent-peer").expect("start compositor");
    let mut client = TestClient::connect(compositor.socket_path()).expect("connect client");
    let mut session = client.surface_session().expect("bind surface session");
    compositor.stop_answering().expect("silence the compositor");
    let (roundtrip_finished, blocked_roundtrip) = channel();
    spawn(move || roundtrip_finished.send(session.roundtrip().is_ok()));
    sleep(BLOCKING_HEAD_START);

    let (window_finished, window_outcome) = channel();
    spawn(move || window_finished.send(open_window_error_kind(&mut client)));

    assert_eq!(
        window_outcome.recv_timeout(OPEN_WINDOW_DEADLINE + OPEN_WINDOW_MARGIN),
        Ok(Some(ErrorKind::TimedOut)),
        "open_window must return TimedOut within {OPEN_WINDOW_MARGIN:?} of its deadline of \
         {OPEN_WINDOW_DEADLINE:?} while a surface roundtrip is blocked"
    );
    assert_eq!(
        blocked_roundtrip.try_recv(),
        Err(TryRecvError::Empty),
        "the surface roundtrip must still be blocked when open_window returns"
    );
}
