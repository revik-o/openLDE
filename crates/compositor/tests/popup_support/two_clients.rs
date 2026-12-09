use std::time::Duration;

use bon::Builder;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{TestClient, TestPopup, TestWindow};
use openlde_window_management::Rectangle as OutputRectangle;

use super::{
    MENU_ORIGIN, MENU_SIZE, PARENT_SIZE, centre_of, click_at, dispatch_both_for, dispatch_while,
    on_output, open_single, pressed_buttons, relative,
};

const SETTLE_TIME: Duration = Duration::from_millis(150);

#[derive(Builder)]
pub struct TwoClients {
    pub lower_client: TestClient,
    pub lower_window: TestWindow,
    pub upper_client: TestClient,
    pub upper_window: TestWindow,
    pub lower_geometry: OutputRectangle,
    pub upper_geometry: OutputRectangle,
}

pub fn open_two_clients(running: &RunningCompositor) -> Option<TwoClients> {
    let (lower_client, lower_window, lower_geometry) = open_single(running, PARENT_SIZE)?;
    let (upper_client, upper_window, upper_geometry) = open_single(running, PARENT_SIZE)?;
    Some(
        TwoClients::builder()
            .lower_client(lower_client)
            .lower_window(lower_window)
            .upper_client(upper_client)
            .upper_window(upper_window)
            .lower_geometry(lower_geometry)
            .upper_geometry(upper_geometry)
            .build(),
    )
}

pub fn click_upper_window(running: &RunningCompositor, scene: &mut TwoClients) -> Option<()> {
    click_at(running, centre_of(scene.upper_geometry)).ok()?;
    let window = &scene.upper_window;
    dispatch_while(&mut scene.upper_client, || {
        pressed_buttons(&window.pointer_events()).is_empty()
    })
    .ok()
}

pub fn click_inside_popup(
    running: &RunningCompositor,
    scene: &mut TwoClients,
    popup: &TestPopup,
) -> Option<()> {
    let area = on_output(scene.upper_geometry, relative(MENU_ORIGIN, MENU_SIZE))?;
    click_at(running, centre_of(area)).ok()?;
    dispatch_while(&mut scene.upper_client, || {
        pressed_buttons(&popup.pointer_events()).is_empty()
    })
    .ok()
}

pub fn click_outside_popup(
    running: &RunningCompositor,
    scene: &mut TwoClients,
    popup: &TestPopup,
) -> Option<()> {
    let lower = scene.lower_geometry;
    click_at(running, (f64::from(lower.x + 1), f64::from(lower.y + 1))).ok()?;
    dispatch_while(&mut scene.upper_client, || !popup.dismissed()).ok()?;
    dispatch_both_for(
        &mut scene.lower_client,
        &mut scene.upper_client,
        SETTLE_TIME,
    )
    .ok()
}
