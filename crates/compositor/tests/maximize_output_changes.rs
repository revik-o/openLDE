#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared background helpers"
)]
mod background_support;
#[path = "maximize_support/containment.rs"]
mod containment;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared maximize helpers"
)]
mod maximize_support;
#[path = "maximize_support/own_process.rs"]
mod own_process;
#[expect(
    dead_code,
    reason = "this test binary uses only the output record builder of the hotplug helpers"
)]
#[path = "output_hotplug_support/records.rs"]
mod records;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared shell event helpers"
)]
mod shell_events_support;

use bon::Builder;
use containment::lies_inside;
use maximize_support::{MaximizeDesktop, drag_area_point, observed};
use openlde_compositor::{Compositor, HeadlessOutput};
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, TestClient, TestWindow, WindowRequest, runtime_directory,
};
use openlde_window_management::{OutputRecord, Rectangle};
use own_process::run_in_own_process;
use records::output;

const MAXIMIZED_TITLE: &str = "Filling";
const FLOATING_TITLE: &str = "Floating";
const CONTENT: (u32, u32) = (200, 120);
const SMALL: (u32, u32) = (800, 600);
const LARGE: (u32, u32) = (1000, 700);
const PRIMARY: (u32, u32) = (1920, 1080);
const SECOND: (u32, u32) = (1024, 768);
const SHORTER_PRIMARY: (u32, u32) = (1920, 900);
const BELOW_TITLE_BAR: (u32, u32) = (800, 24);

type Shown = (bool, Option<Rectangle>);
type Observed = (Shown, Option<(i32, i32)>);
type Screens = (Option<HeadlessOutput>, Option<Vec<OutputRecord>>);
type Unchanged = (Observed, usize);
type Running = (bool, bool);
type Configured = (bool, Option<(i32, i32)>);
type Captured = Option<Rectangle>;

#[derive(Builder, Debug, PartialEq)]
struct Refit {
    maximized: Observed,
    floating_size: Option<(i32, i32)>,
    floating_inside: bool,
    floating_maximized: bool,
    restored: Shown,
}

fn request(title: &str) -> WindowRequest {
    WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.MaximizeOutputChanges")
        .width(CONTENT.0)
        .height(CONTENT.1)
        .colour(Colour::opaque(32, 96, 160))
        .decoration(DecorationPreference::ServerSide)
        .build()
}

fn start_desktop((headless_output, outputs): Screens) -> Option<MaximizeDesktop> {
    let directory = runtime_directory("openlde-maximize-output-").ok()?;
    let running = Compositor::builder()
        .maybe_headless_output(headless_output)
        .maybe_outputs(outputs)
        .socket_name("wayland")
        .runtime_directory(directory.path().to_path_buf())
        .build()
        .start_headless()
        .ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let window = client.open_window(&request(MAXIMIZED_TITLE)).ok()?;
    let desktop = MaximizeDesktop::builder()
        .window(window)
        .client(client)
        .running(running)
        .runtime_directory(directory)
        .build();
    Some(desktop)
}

fn open_desktop((width, height): (u32, u32)) -> Option<(MaximizeDesktop, TestWindow)> {
    let output = HeadlessOutput::builder()
        .width(width)
        .height(height)
        .scale(1.0)
        .build();
    let mut desktop = start_desktop((Some(output), None))?;
    let floating = desktop.client.open_window(&request(FLOATING_TITLE)).ok()?;
    Some((desktop, floating))
}

fn area((width, height): (u32, u32)) -> Rectangle {
    Rectangle::builder()
        .x(0)
        .y(0)
        .width(width.cast_signed())
        .height(height.cast_signed())
        .build()
}

fn size_of(frame: Rectangle) -> (i32, i32) {
    (frame.width, frame.height)
}

fn refit_after_host_resize(before: (u32, u32), after: (u32, u32)) -> Option<(Refit, Refit)> {
    let (mut desktop, floating_window) = open_desktop(before)?;
    let remembered = desktop.frame();
    let beside = desktop.running.window_frame(FLOATING_TITLE).ok()?;
    desktop.client.request_maximize(&desktop.window).ok()?;
    desktop.observe_once_shown((true, Some(area(before))));

    desktop.running.resize_host(after.0, after.1).ok()?;
    let maximized = desktop.observe_once_shown((true, Some(area(after))));
    let floating = desktop.running.window_frame(FLOATING_TITLE).ok()?;
    desktop.client.request_unmaximize(&desktop.window).ok()?;
    let restored = desktop.observe_once_shown((false, remembered)).0;

    let actual = Refit::builder()
        .maximized(maximized)
        .maybe_floating_size(floating.map(size_of))
        .floating_inside(floating.is_some_and(|frame| lies_inside(frame, area(after))))
        .floating_maximized(floating_window.configured_maximized())
        .restored(restored)
        .build();
    let expected = Refit::builder()
        .maximized(observed(true, area(after)))
        .maybe_floating_size(beside.map(size_of))
        .floating_inside(true)
        .floating_maximized(false)
        .restored((false, remembered))
        .build();
    Some((actual, expected))
}

fn open_on_two_outputs() -> Option<MaximizeDesktop> {
    start_desktop((None, Some(vec![output(1, PRIMARY), output(2, SECOND)])))
}

fn second_output_area() -> Rectangle {
    Rectangle::builder()
        .x(PRIMARY.0.cast_signed())
        .y(0)
        .width(SECOND.0.cast_signed())
        .height(SECOND.1.cast_signed())
        .build()
}

fn primary_window_after_primary_shrank() -> Option<(Observed, Observed)> {
    let mut desktop = open_on_two_outputs()?;
    desktop.client.request_maximize(&desktop.window).ok()?;
    desktop.observe_once_shown((true, Some(area(PRIMARY))));

    desktop.running.resize_host(SMALL.0, SMALL.1).ok()?;
    let actual = desktop.observe_once_shown((true, Some(area(SMALL))));
    Some((actual, observed(true, area(SMALL))))
}

fn second_window_around_primary_height_change() -> Option<(Observed, Unchanged)> {
    let mut desktop = open_on_two_outputs()?;
    let (grip_x, grip_y) = drag_area_point(desktop.frame()?);
    desktop.press_move_release((grip_x, grip_y), (grip_x + PRIMARY.0.cast_signed(), grip_y))?;
    desktop.settled();
    desktop.client.request_maximize(&desktop.window).ok()?;
    let before = desktop.observe_once_shown((true, Some(second_output_area())));
    let configures_before = desktop.window.maximized_configures().len();

    desktop
        .running
        .resize_host(SHORTER_PRIMARY.0, SHORTER_PRIMARY.1)
        .ok()?;
    let after = (desktop.settled(), desktop.window.latest_configure_size());
    let new_configures = desktop.window.maximized_configures().len() - configures_before;
    Some((before, (after, new_configures)))
}

fn maximized_window_after_shrinking_below_title_bar()
-> Option<(Observed, Running, Configured, Captured)> {
    let output = HeadlessOutput::builder()
        .width(SMALL.0)
        .height(SMALL.1)
        .scale(1.0)
        .build();
    let mut desktop = start_desktop((Some(output), None))?;
    desktop.client.request_maximize(&desktop.window).ok()?;
    let before = desktop.observe_once_shown((true, Some(area(SMALL))));

    let resized = desktop
        .running
        .resize_host(BELOW_TITLE_BAR.0, BELOW_TITLE_BAR.1)
        .is_ok();
    desktop.settled();
    let answering = desktop.running.window_frame(MAXIMIZED_TITLE).is_ok();
    let configured = (
        desktop.window.configured_maximized(),
        desktop.window.latest_configure_size(),
    );
    let captured = desktop.usable_area();
    Some((before, (resized, answering), configured, captured))
}

fn check_survival_below_title_bar() {
    let outcome = maximized_window_after_shrinking_below_title_bar();
    let width = BELOW_TITLE_BAR.0.cast_signed();
    let heights = 1..=BELOW_TITLE_BAR.1.cast_signed();

    assert_eq!(
        outcome.map(|(before, running, ..)| (before, running)),
        Some((observed(true, area(SMALL)), (true, true))),
        "(((configured maximized, frame), configured content size) before the output shrinks, (the resize to {BELOW_TITLE_BAR:?} was answered, the compositor answers afterwards)): the window must start maximized on the {SMALL:?} usable area and the compositor must keep running"
    );
    let configured = outcome.map(|(_, _, configured, _)| configured);
    assert!(
        configured.is_some_and(|(maximized, size)| maximized
            && size.is_some_and(|(across, down)| across == width && heights.contains(&down))),
        "(configured maximized, content size) {configured:?} on a {BELOW_TITLE_BAR:?} output: the window must stay maximized with a content width of {width} and a content height within {heights:?}, never zero or negative"
    );
    let captured = outcome.and_then(|(.., captured)| captured);
    assert_eq!(
        captured,
        Some(area(BELOW_TITLE_BAR)),
        "area of the frame rendered and captured after the output shrank to {BELOW_TITLE_BAR:?}, lower than the title bar: rendering must succeed at the new size without crashing the compositor"
    );
}

#[test]
fn a_maximized_window_survives_an_output_lower_than_its_title_bar() {
    let (survived, report) = run_in_own_process(
        "a_maximized_window_survives_an_output_lower_than_its_title_bar",
        check_survival_below_title_bar,
    )
    .expect("start the scenario process");

    assert!(
        survived,
        "a maximized window on an output shrunk to {BELOW_TITLE_BAR:?}, lower than its title bar: the compositor must keep running and never configure a zero or negative content size, but the scenario process ended with {report}"
    );
}

#[test]
fn a_maximized_window_refits_to_its_own_output() {
    let (actual, expected) = primary_window_after_primary_shrank().expect("run the scenario");

    assert_eq!(
        actual, expected,
        "((configured maximized, frame), configured content size) of a window maximized on the {PRIMARY:?} primary after the primary changed to {SMALL:?} px beside a {SECOND:?} second output: the window must be configured with and framed as the primary's new usable area, not the second output's"
    );
}

#[test]
fn a_maximized_window_on_an_unchanged_output_stays() {
    let (before, actual) = second_window_around_primary_height_change().expect("run the scenario");
    let filling = observed(true, second_output_area());

    assert_eq!(
        before, filling,
        "((configured maximized, frame), configured content size) of the window before the primary changes: it must be configured maximized with the usable area of the {SECOND:?} second output as frame and size"
    );
    assert_eq!(
        actual,
        (filling, 0),
        "(((configured maximized, frame), configured content size), configures received) of a window maximized on the {SECOND:?} second output after only the {PRIMARY:?} primary's height changed to {SHORTER_PRIMARY:?}: the window must keep its frame and receive no configure"
    );
}

#[test]
fn a_grown_output_refits_its_maximized_window() {
    let (actual, expected) = refit_after_host_resize(SMALL, LARGE).expect("run the scenario");

    assert_eq!(
        actual, expected,
        "(((configured maximized, frame), configured content size) after the host grew from {SMALL:?} to {LARGE:?} px, size of the floating window, whether it lies inside the output, whether it was configured maximized, (configured maximized, frame) after unmaximizing): the maximized window must be configured maximized and framed as the new usable area, the floating window must keep its size, and unmaximizing must restore the remembered floating frame"
    );
}

#[test]
fn a_shrunk_output_refits_its_maximized_window() {
    let (actual, expected) = refit_after_host_resize(LARGE, SMALL).expect("run the scenario");

    assert_eq!(
        actual, expected,
        "(((configured maximized, frame), configured content size) after the host shrank from {LARGE:?} to {SMALL:?} px, size of the floating window, whether it lies inside the output, whether it was configured maximized, (configured maximized, frame) after unmaximizing): the maximized frame must never stay larger than the output, the floating window must keep its size, and unmaximizing must restore the remembered floating frame"
    );
}
