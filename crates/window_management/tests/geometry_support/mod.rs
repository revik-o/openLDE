use openlde_window_management::Rectangle;

pub fn rectangle((x, y): (i32, i32), (width, height): (i32, i32)) -> Rectangle {
    Rectangle::builder()
        .x(x)
        .y(y)
        .width(width)
        .height(height)
        .build()
}
