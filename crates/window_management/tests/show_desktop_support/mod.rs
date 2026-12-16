use openlde_window_management::Rectangle;

pub const STRIP: i32 = 40;
pub const TOLERANCE: f64 = 1.5;

pub fn output() -> Rectangle {
    Rectangle::builder()
        .x(0)
        .y(0)
        .width(1920)
        .height(1080)
        .build()
}

pub fn ray_through(window: Rectangle, output: Rectangle) -> (f64, f64) {
    let horizontal = (window.x - output.x) * 2 + window.width - output.width;
    let vertical = (window.y - output.y) * 2 + window.height - output.height;
    (f64::from(horizontal) / 2.0, f64::from(vertical) / 2.0)
}

pub fn displacement(before: Rectangle, after: Rectangle) -> (f64, f64) {
    (
        f64::from(after.x) - f64::from(before.x),
        f64::from(after.y) - f64::from(before.y),
    )
}

pub fn visible_size(window: Rectangle, output: Rectangle) -> (i32, i32) {
    let horizontal =
        (window.x + window.width).min(output.x + output.width) - window.x.max(output.x);
    let vertical =
        (window.y + window.height).min(output.y + output.height) - window.y.max(output.y);
    (horizontal.max(0), vertical.max(0))
}
