use openlde_end_to_end_testing::PointerEvent;

use super::clicks::{LEFT_BUTTON, RIGHT_BUTTON, await_control_press, click_at, events_since};
use super::fill::{BLACK, output_of, shown};
use super::small_fullscreen::{
    SmallFullscreen, beneath_points, centred_buffer, open_small_fullscreen,
};

type Clicked = ([bool; 3], Vec<PointerEvent>);

fn black_at(desktop: &SmallFullscreen, point: (i32, i32), rest: (i32, i32)) -> Option<bool> {
    desktop
        .running
        .move_pointer_to(f64::from(rest.0), f64::from(rest.1))
        .ok()?;
    let capture = desktop.running.render_frame().ok()?;
    Some(shown(&capture, point).1 == Some(BLACK))
}

pub fn click_on_the_fill() -> Option<Clicked> {
    let mut desktop = open_small_fullscreen()?;
    let buffer = centred_buffer(output_of(&desktop.running.render_frame().ok()?));
    let point = beneath_points(desktop.beneath, buffer).first().copied()?;
    let centre = (buffer.x + buffer.width / 2, buffer.y + buffer.height / 2);
    let black_before = black_at(&desktop, point, centre)?;
    desktop.client.dispatch_pending().ok()?;
    let earlier = desktop.beneath_window.pointer_events().len();
    click_at(&desktop.running, point, LEFT_BUTTON)?;
    let black_after = black_at(&desktop, point, centre)?;
    click_at(&desktop.running, centre, RIGHT_BUTTON)?;
    let windows = [&desktop.window, &desktop.beneath_window];
    let control = await_control_press(&mut desktop.client, &windows)?;
    let reached_beneath = events_since(&desktop.beneath_window, earlier);
    Some(([black_before, black_after, control], reached_beneath))
}
