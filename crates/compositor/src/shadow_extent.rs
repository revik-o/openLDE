use openlde_window_management::Rectangle;

use crate::window_shadow::window_shadow;

pub(crate) fn shadow_extent(frame: Rectangle, focused: bool) -> Rectangle {
    let shadow = window_shadow(focused);
    let (offset_x, offset_y) = shadow.offset();
    let blur = shadow.blur_radius().cast_signed();
    Rectangle {
        x: frame.x + offset_x - blur,
        y: frame.y + offset_y - blur,
        width: frame.width + 2 * blur,
        height: frame.height + 2 * blur,
    }
}
