use crate::rectangle::Rectangle;
use num_traits::ToPrimitive;

const STRIP: i32 = 40;

#[must_use]
pub fn show_desktop_layout(
    output: Rectangle,
    windows: &[Rectangle],
    progress: f64,
) -> Vec<Rectangle> {
    windows
        .iter()
        .map(|window| moved_window(output, *window, progress))
        .collect()
}

fn moved_window(output: Rectangle, window: Rectangle, progress: f64) -> Rectangle {
    let (ray_x, ray_y) = ray_from_centre(output, window);
    let travel = full_travel(output, window, (ray_x, ray_y)) * progress;
    Rectangle {
        x: shifted(window.x, ray_x * travel),
        y: shifted(window.y, ray_y * travel),
        ..window
    }
}

fn ray_from_centre(output: Rectangle, window: Rectangle) -> (f64, f64) {
    let horizontal = (window.x - output.x) * 2 + window.width - output.width;
    let vertical = (window.y - output.y) * 2 + window.height - output.height;
    if horizontal == 0 && vertical == 0 {
        (1.0, 0.0)
    } else {
        (f64::from(horizontal), f64::from(vertical))
    }
}

fn full_travel(output: Rectangle, window: Rectangle, (ray_x, ray_y): (f64, f64)) -> f64 {
    let horizontal = axis_travel((window.x, window.width), (output.x, output.width), ray_x);
    let vertical = axis_travel((window.y, window.height), (output.y, output.height), ray_y);
    horizontal.min(vertical).max(0.0)
}

fn axis_travel(window: (i32, i32), output: (i32, i32), direction: f64) -> f64 {
    let (start, length) = window;
    let (origin, extent) = output;
    if direction > 0.0 {
        f64::from(origin + extent - STRIP - start) / direction
    } else if direction < 0.0 {
        f64::from(start + length - origin - STRIP) / -direction
    } else {
        f64::INFINITY
    }
}

fn shifted(position: i32, shift: f64) -> i32 {
    shift
        .round()
        .to_i32()
        .map_or(position, |step| position.saturating_add(step))
}
