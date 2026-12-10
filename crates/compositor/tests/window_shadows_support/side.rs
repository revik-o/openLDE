use openlde_window_management::Rectangle;

#[derive(Clone, Copy)]
pub enum Side {
    Above,
    Below,
    Left,
    Right,
}

pub const SIDES: [Side; 4] = [Side::Above, Side::Below, Side::Left, Side::Right];

pub fn outside(area: Rectangle, side: Side, distance: i32) -> (i32, i32) {
    let middle = (area.x + area.width / 2, area.y + area.height / 2);
    match side {
        Side::Above => (middle.0, area.y - 1 - distance),
        Side::Below => (middle.0, area.y + area.height + distance),
        Side::Left => (area.x - 1 - distance, middle.1),
        Side::Right => (area.x + area.width + distance, middle.1),
    }
}
