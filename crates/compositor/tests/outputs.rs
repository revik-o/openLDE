use std::fs::create_dir_all;
use std::os::unix::net::UnixStream;
use std::path::Path;

use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{OutputDescription, TestClient};
use openlde_window_management::{OutputIdentifier, OutputRecord};
use wayland_client::protocol::wl_registry::{Event, WlRegistry};
use wayland_client::{Connection, Dispatch, QueueHandle};

#[derive(Default)]
struct RegistryEvents {
    output_globals: usize,
}

impl Dispatch<WlRegistry, ()> for RegistryEvents {
    fn event(
        state: &mut Self,
        _registry: &WlRegistry,
        event: Event,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let Event::Global { interface, .. } = event
            && interface == "wl_output"
        {
            state.output_globals += 1;
        }
    }
}

fn output(identifier: u64, name: &str, scale: f64) -> OutputRecord {
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(identifier))
        .name(name)
        .pixel_width(1800)
        .pixel_height(1200)
        .scale(scale)
        .build()
}

fn start_compositor(name: &str) -> Result<RunningCompositor, CompositorError> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    create_dir_all(&directory).map_err(|_| CompositorError::Unavailable)?;
    Compositor::builder()
        .outputs(vec![output(1, "TEST-1", 1.5)])
        .socket_name("wayland")
        .runtime_directory(directory)
        .build()
        .start_headless()
}

#[test]
fn client_sees_output_mode_and_scale() {
    let running = start_compositor("output-mode").expect("start compositor");
    let client = TestClient::connect(running.socket_path()).expect("connect client");
    let outputs = client.outputs().expect("read outputs");
    assert_eq!(outputs.len(), 1, "client must see the configured output");
    let first = outputs.first().expect("configured output");
    assert_eq!(first.name(), "TEST-1", "output name must be advertised");
    let (width, height, refresh) = first.mode();
    assert_eq!(
        (width, height),
        (1800, 1200),
        "mode must use pixel dimensions"
    );
    assert!(refresh > 0, "mode refresh must be positive in millihertz");
    assert_eq!(first.scale(), 2, "fractional scale must round up");
    assert_eq!(
        first.logical_position(),
        (0, 0),
        "first output starts at the origin"
    );
    assert_eq!(
        first.logical_size(),
        (1200, 800),
        "logical size must account for fractional scale"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn second_output_adds_a_global() {
    let running = start_compositor("output-hotplug").expect("start compositor");
    let client = TestClient::connect(running.socket_path()).expect("connect client");
    let stream = UnixStream::connect(running.socket_path()).expect("connect registry client");
    let connection = Connection::from_socket(stream).expect("create registry connection");
    let mut queue = connection.new_event_queue::<RegistryEvents>();
    let _registry = connection.display().get_registry(&queue.handle(), ());
    let mut events = RegistryEvents::default();
    queue.roundtrip(&mut events).expect("read initial globals");
    assert_eq!(
        events.output_globals, 1,
        "registry initially sees one output"
    );
    let before = client.outputs().expect("read initial outputs");
    running
        .connect_output(output(2, "TEST-2", 2.0))
        .expect("connect second output");
    queue.roundtrip(&mut events).expect("read new globals");
    assert_eq!(
        events.output_globals, 2,
        "existing registry must receive the new output global"
    );
    let after = client
        .outputs()
        .expect("roundtrip and read updated outputs");
    assert_eq!(
        after.len(),
        2,
        "connected client must see the new output global"
    );
    assert_eq!(before.len(), 1, "client initially sees one output");
    let second = after
        .iter()
        .find(|entry| entry.name() == "TEST-2")
        .expect("second output name");
    assert_second_output(second);
    running.stop().expect("stop compositor");
}

fn assert_second_output(second: &OutputDescription) {
    assert_eq!(
        second.logical_position(),
        (1200, 0),
        "second output follows the first"
    );
    assert_eq!(
        second.logical_size(),
        (900, 600),
        "second output has its own logical size"
    );
    assert_eq!(second.scale(), 2, "second output has its own scale");
}

#[test]
fn output_name_with_embedded_nul_is_rejected() {
    let running = start_compositor("output-nul").expect("start compositor");
    let result = running.connect_output(output(2, "TEST\0-2", 1.0));
    assert!(
        result.is_err(),
        "output names containing NUL must be rejected"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn duplicate_output_name_is_rejected() {
    let running = start_compositor("output-duplicate").expect("start compositor");
    let result = running.connect_output(output(2, "TEST-1", 1.0));
    assert!(result.is_err(), "duplicate output names must be rejected");
    running.stop().expect("stop compositor");
}
