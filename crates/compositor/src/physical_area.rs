use openlde_window_management::Rectangle;
use smithay::utils::{Logical, Physical, Rectangle as SmithayRectangle};

pub(crate) fn physical_area(area: Rectangle, scale: f64) -> SmithayRectangle<i32, Physical> {
    SmithayRectangle::<i32, Logical>::new((area.x, area.y).into(), (area.width, area.height).into())
        .to_f64()
        .to_physical(scale)
        .to_i32_round::<i32>()
}
