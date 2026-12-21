use bon::Builder;
use openlde_window_management::Rectangle;
use smithay::utils::{Logical, Physical, Point, Rectangle as SmithayRectangle, Scale, Size};

use crate::physical_area::physical_area;

#[derive(Clone, Copy, Builder)]
pub(crate) struct ScreenBounds {
    pub(crate) origin: (i32, i32),
    pub(crate) size: Size<i32, Physical>,
    pub(crate) scale: f64,
}

impl ScreenBounds {
    pub(crate) fn offset(&self) -> Point<i32, Physical> {
        let (x, y) = self.origin;
        Point::<i32, Logical>::from((-x, -y))
            .to_f64()
            .to_physical(self.scale)
            .to_i32_round()
    }

    pub(crate) fn covering(&self, frame: Rectangle) -> SmithayRectangle<i32, Physical> {
        if self.is_own(frame) {
            let offset = self.offset();
            SmithayRectangle::new((-offset.x, -offset.y).into(), self.size)
        } else {
            SmithayRectangle::<i32, Logical>::new(
                (frame.x, frame.y).into(),
                (frame.width, frame.height).into(),
            )
            .to_f64()
            .to_physical(self.scale)
            .to_i32_down()
        }
    }

    pub(crate) fn logical_frame(&self) -> Rectangle {
        let logical = self
            .size
            .to_f64()
            .to_logical(self.scale)
            .to_i32_round::<i32>();
        Rectangle {
            x: self.origin.0,
            y: self.origin.1,
            width: logical.w,
            height: logical.h,
        }
    }

    pub(crate) fn stretch(&self, frame: Rectangle) -> Scale<f64> {
        let rounded = physical_area(frame, self.scale).size;
        let covered = self.covering(frame).size;
        let ratio = |native: i32, drawn: i32| {
            if drawn > 0 {
                f64::from(native) / f64::from(drawn)
            } else {
                1.0
            }
        };
        Scale::from((ratio(covered.w, rounded.w), ratio(covered.h, rounded.h)))
    }

    fn is_own(&self, frame: Rectangle) -> bool {
        (frame.x, frame.y) == self.origin
    }
}
