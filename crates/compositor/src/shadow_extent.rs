use openlde_theme::{ColourScheme, ShadowTokens};
use openlde_window_management::Rectangle;

pub(crate) fn shadow_extent(frame: Rectangle, focused: bool) -> Rectangle {
    let tokens = ShadowTokens::for_scheme(ColourScheme::DEFAULT);
    let shadow = if focused {
        tokens.focused()
    } else {
        tokens.unfocused()
    };
    let (offset_x, offset_y) = shadow.offset();
    let blur = shadow.blur_radius().cast_signed();
    Rectangle {
        x: frame.x + offset_x - blur,
        y: frame.y + offset_y - blur,
        width: frame.width + 2 * blur,
        height: frame.height + 2 * blur,
    }
}
