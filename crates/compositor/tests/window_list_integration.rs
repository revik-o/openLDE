mod registry_support;
mod support;
mod temporary_compositor;
mod temporary_compositor_stop;
mod window_list_support;

use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{Colour, TestClient, TestClientError, TestWindow, WindowRequest};
use openlde_window_management::{
    OutputIdentifier, OutputRecord, Placement, Rectangle, Size, WindowIdentifier,
};
use temporary_compositor::{TemporaryCompositor, temporary_directory};

use support::start_compositor;
use window_list_support::{HEIGHT, RenamableWindow, WIDTH};

type ListedWindows = Vec<(WindowIdentifier, String)>;

fn open_sized_window(
    client: &mut TestClient,
    title: &str,
    application_identifier: &str,
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier(application_identifier)
        .width(WIDTH.unsigned_abs())
        .height(HEIGHT.unsigned_abs())
        .colour(Colour::opaque(12, 34, 56))
        .build();
    client.open_window(&request)
}

fn listed_windows(running: &RunningCompositor) -> Result<ListedWindows, CompositorError> {
    Ok(running
        .window_list_snapshot()?
        .into_iter()
        .map(|record| (record.identifier, record.title))
        .collect())
}

fn listed_titles(windows: &[(WindowIdentifier, String)]) -> Vec<&str> {
    windows.iter().map(|(_, title)| title.as_str()).collect()
}

fn start_without_outputs(name: &str) -> Result<TemporaryCompositor, CompositorError> {
    let directory = temporary_directory(name)?;
    let compositor = Compositor::builder()
        .outputs(Vec::new())
        .runtime_directory(directory.path().to_path_buf())
        .socket_name("wayland")
        .build();
    TemporaryCompositor::start(compositor, directory)
}

fn small_output() -> (OutputRecord, Rectangle) {
    let record = OutputRecord::builder()
        .identifier(OutputIdentifier::new(1))
        .name("TEST-1")
        .pixel_width(1280)
        .pixel_height(720)
        .scale(1.0)
        .build();
    let usable_area = Rectangle::builder()
        .x(0)
        .y(0)
        .width(1280)
        .height(720)
        .build();
    (record, usable_area)
}

#[test]
fn mapped_toplevel_appears_in_the_window_list_with_its_title() {
    let running = start_compositor("window-list").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let request = WindowRequest::builder()
        .title("Files")
        .application_identifier("org.openlde.Files")
        .width(320)
        .height(200)
        .colour(Colour::opaque(12, 34, 56))
        .build();

    let window = client.open_window(&request).expect("map a window");
    let records = running
        .window_list_snapshot()
        .expect("read the window list");
    let names: Vec<_> = records
        .iter()
        .map(|record| {
            (
                record.title.as_str(),
                record.application_identifier.as_str(),
            )
        })
        .collect();

    assert_eq!(
        names,
        [("Files", "org.openlde.Files")],
        "the mapped toplevel must be in the window list with its title and application identifier"
    );
    drop(window);
    running.stop().expect("stop compositor");
}

#[test]
fn mapped_toplevel_gets_the_placement_policy_position() {
    let running = start_compositor("window-placement").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let usable_area = Rectangle::builder()
        .x(0)
        .y(0)
        .width(1920)
        .height(1080)
        .build();
    let policy = Placement::builder()
        .usable_area(usable_area)
        .cascade_step(32)
        .build();
    let first = policy.place(Size::new(WIDTH, HEIGHT), &[]);
    let second = policy.place(Size::new(WIDTH, HEIGHT), &[first]);

    let _files = open_sized_window(&mut client, "Files", "org.openlde.Files").expect("map");
    let _terminal =
        open_sized_window(&mut client, "Terminal", "org.openlde.Terminal").expect("map");
    let geometries: Vec<_> = listed_windows(&running)
        .expect("read the window list")
        .into_iter()
        .map(|(identifier, _)| {
            running
                .window_geometry(identifier)
                .expect("read the window geometry")
        })
        .collect();

    assert_eq!(
        geometries,
        [Some(first), Some(second)],
        "windows must be centred in the usable area and cascade as the placement policy says"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn unmapped_toplevel_leaves_the_window_list() {
    let running = start_compositor("window-removal").expect("start headless compositor");
    let [mut files, _terminal] = [
        ("Files", "org.openlde.Files"),
        ("Terminal", "org.openlde.Terminal"),
    ]
    .map(|(title, application_identifier)| {
        RenamableWindow::map(running.socket_path(), title, application_identifier)
            .expect("map a toplevel")
    });
    let before = listed_windows(&running).expect("read the window list");
    assert_eq!(
        listed_titles(&before),
        ["Files", "Terminal"],
        "both toplevels must be listed before one is destroyed"
    );

    files.destroy_toplevel();
    files
        .process_requests()
        .expect("process toplevel destruction");
    let after = listed_windows(&running).expect("read the window list");

    assert_eq!(
        after,
        before[1..],
        "only the record of the destroyed toplevel must be removed"
    );
    let removed = running
        .window_geometry(before[0].0)
        .expect("read the window geometry");
    assert_eq!(removed, None, "a removed window must have no geometry");
    running.stop().expect("stop compositor");
}

#[test]
fn title_change_after_mapping_updates_the_record_without_restacking() {
    let running = start_compositor("window-title").expect("start headless compositor");
    let mut lower = RenamableWindow::map(running.socket_path(), "Files", "org.openlde.Files")
        .expect("map the lower window");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let _upper = open_sized_window(&mut client, "Terminal", "org.openlde.Terminal").expect("map");
    let before = listed_windows(&running).expect("read the window list");
    assert_eq!(
        listed_titles(&before),
        ["Files", "Terminal"],
        "both toplevels must be listed before the title changes"
    );

    lower.rename("Documents").expect("change the title");
    let after = listed_windows(&running).expect("read the window list");

    assert_eq!(
        after,
        [(before[0].0, "Documents".to_owned()), before[1].clone()],
        "the lower record must take the new title and keep its identifier and position"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn destroyed_surface_leaves_the_window_list() {
    let running = start_compositor("window-surface-removal").expect("start headless compositor");
    let mut files = RenamableWindow::map(running.socket_path(), "Files", "org.openlde.Files")
        .expect("map the window whose surface is destroyed");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let _terminal =
        open_sized_window(&mut client, "Terminal", "org.openlde.Terminal").expect("map");
    let before = listed_windows(&running).expect("read the window list");
    assert_eq!(
        listed_titles(&before),
        ["Files", "Terminal"],
        "both toplevels must be listed before a surface is destroyed"
    );

    files.destroy_surface().expect("destroy the surface");
    let after = listed_windows(&running).expect("read the window list");

    assert_eq!(
        after,
        before[1..],
        "the record of the destroyed surface must be removed"
    );
    let removed = running
        .window_geometry(before[0].0)
        .expect("read the window geometry");
    assert_eq!(removed, None, "a destroyed surface must have no geometry");
    running.stop().expect("stop compositor");
}

#[test]
fn window_mapped_without_outputs_is_placed_when_the_first_output_connects() {
    let running = start_without_outputs("window-without-outputs").expect("start compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let _files = open_sized_window(&mut client, "Files", "org.openlde.Files").expect("map");
    let listed = listed_windows(&running).expect("read the window list");
    assert_eq!(
        listed_titles(&listed),
        ["Files"],
        "a toplevel mapped without outputs must be listed"
    );
    let (output, usable_area) = small_output();
    let expected = Placement::builder()
        .usable_area(usable_area)
        .cascade_step(32)
        .build()
        .place(Size::new(WIDTH, HEIGHT), &[]);

    running.connect_output(output).expect("connect an output");
    let geometry = running
        .window_geometry(listed[0].0)
        .expect("read the window geometry");

    assert_eq!(
        geometry,
        Some(expected),
        "the first connected output must give the waiting window a placement"
    );
    running.stop().expect("stop compositor");
}
