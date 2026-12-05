use bon::Builder;

use crate::Rectangle;

#[derive(Builder, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ReservedEdges {
    #[builder(default)]
    pub top: u32,
    #[builder(default)]
    pub right: u32,
    #[builder(default)]
    pub bottom: u32,
    #[builder(default)]
    pub left: u32,
}

impl ReservedEdges {
    pub(crate) fn shrink(self, area: Rectangle) -> Rectangle {
        let (x, width) = shrink_span((area.x, area.width), self.left, self.right);
        let (y, height) = shrink_span((area.y, area.height), self.top, self.bottom);
        Rectangle::builder()
            .x(x)
            .y(y)
            .width(width)
            .height(height)
            .build()
    }
}

fn shrink_span((start, length): (i32, i32), leading: u32, trailing: u32) -> (i32, i32) {
    let leading = clamp_to(leading, length);
    let remaining = length - leading;
    (
        start.saturating_add(leading),
        remaining - clamp_to(trailing, remaining),
    )
}

fn clamp_to(reserved: u32, available: i32) -> i32 {
    i32::try_from(reserved).map_or(available, |reserved| reserved.min(available))
}
