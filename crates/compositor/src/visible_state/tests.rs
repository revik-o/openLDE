use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use openlde_configuration::KeyboardLayout;
use openlde_end_to_end_testing::{
    Colour, OPEN_WINDOW_DEADLINE, TestClient, TestClientError, WindowRequest, runtime_directory,
};
use openlde_window_management::{OutputIdentifier, OutputRecord};
use smithay::input::pointer::CursorImageStatus;
use smithay::reexports::calloop::EventLoop;
use smithay::reexports::wayland_server::ListeningSocket;

use crate::compositor::serve_clients;
use crate::compositor_state::HeadlessState;
use crate::input_action::InputAction;
use crate::offscreen_output::OffscreenOutput;

const WINDOW_TITLE: &str = "Pointed";
const DISPATCH_INTERVAL: Duration = Duration::from_millis(5);

struct Served {
    event_loop: EventLoop<'static, HeadlessState>,
    state: HeadlessState,
}

impl Served {
    fn start(socket_path: PathBuf) -> Option<Self> {
        let socket = ListeningSocket::bind_absolute(socket_path).ok()?;
        let offscreen = OffscreenOutput::builder()
            .background_colour([0, 0, 0, 255])
            .build();
        let (event_loop, mut state, _display) = serve_clients(socket, offscreen, || {}).ok()?;
        let output = OutputRecord::builder()
            .identifier(OutputIdentifier::new(0))
            .name("HEADLESS-1")
            .pixel_width(640)
            .pixel_height(480)
            .scale(1.0)
            .build();
        state.add_keyboard(&KeyboardLayout::default()).ok()?;
        state.connect_output(output).ok()?;
        Some(Self { event_loop, state })
    }

    fn serve_until_reported(&mut self, reports: &Receiver<()>) -> bool {
        let started = Instant::now();
        while started.elapsed() < OPEN_WINDOW_DEADLINE {
            let dispatched = self.event_loop.dispatch(DISPATCH_INTERVAL, &mut self.state);
            match reports.try_recv() {
                Ok(()) => return dispatched.is_ok(),
                Err(TryRecvError::Disconnected) => return false,
                Err(TryRecvError::Empty) => {}
            }
        }
        false
    }

    fn move_pointer_over_window(&mut self) -> bool {
        let Some(frame) = self.state.windows.frame_titled(WINDOW_TITLE) else {
            return false;
        };
        let motion = InputAction::motion_to(f64::from(frame.x + 20), f64::from(frame.y + 20));
        self.state.apply_input(motion).is_ok()
    }
}

fn destroy_own_cursor_surface(
    socket_path: &Path,
    report: &Sender<()>,
    proceed: &Receiver<()>,
) -> Result<(), TestClientError> {
    let mut client = TestClient::connect(socket_path)?;
    let request = WindowRequest::builder()
        .title(WINDOW_TITLE)
        .application_identifier("org.openlde.Cursor")
        .width(200)
        .height(100)
        .colour(Colour::opaque(90, 60, 30))
        .build();
    let window = client.open_window(&request)?;
    let _ = report.send(());
    let started = Instant::now();
    while window.pointer_events().is_empty() && started.elapsed() < OPEN_WINDOW_DEADLINE {
        client.dispatch_pending()?;
        sleep(DISPATCH_INTERVAL);
    }
    client.set_cursor_surface()?;
    let _ = report.send(());
    let _ = proceed.recv();
    client.destroy_cursor_surface()?;
    let _ = report.send(());
    let _ = proceed.recv();
    Ok(())
}

#[test]
fn destroyed_cursor_surface_changes_the_visible_state() {
    let directory = runtime_directory("visible-state").expect("create a runtime directory");
    let socket_path = directory.path().join("wl-visible");
    let mut served = Served::start(socket_path.clone()).expect("serve a headless state");
    let (report, reports) = channel();
    let (proceed, proceeding) = channel();
    let client = spawn(move || destroy_own_cursor_surface(&socket_path, &report, &proceeding));

    let opened = served.serve_until_reported(&reports);
    let moved = served.move_pointer_over_window();
    let set = served.serve_until_reported(&reports);
    let surface_shown = matches!(
        served.state.cursor.drawn_status(),
        CursorImageStatus::Surface(_)
    );
    let before = served.state.visible_state();
    let _ = proceed.send(());
    let destroyed = served.serve_until_reported(&reports);
    let after = served.state.visible_state();
    drop(proceed);
    drop(served);
    let outcome = client.join();

    assert_eq!(
        [opened, moved, set, surface_shown, destroyed],
        [true; 5],
        "opened, pointer moved, surface set, surface shown, surface destroyed: {outcome:?}"
    );
    assert!(
        after != before,
        "destroying the cursor surface with the pointer standing still must change the visible state"
    );
}
