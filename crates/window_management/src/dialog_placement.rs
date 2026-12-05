use crate::Rectangle;

pub struct DialogPlacement;

impl DialogPlacement {
    pub fn centred(
        parent_geometry: Rectangle,
        size: (i32, i32),
        usable_area: Rectangle,
    ) -> Rectangle {
        let (requested_width, requested_height) = size;
        let usable_width = usable_area.width.max(0);
        let usable_height = usable_area.height.max(0);
        let width = requested_width.clamp(0, usable_width);
        let height = requested_height.clamp(0, usable_height);
        let horizontal = Self::centred_axis(
            (parent_geometry.x, parent_geometry.width),
            width,
            (usable_area.x, usable_width),
        );
        let vertical = Self::centred_axis(
            (parent_geometry.y, parent_geometry.height),
            height,
            (usable_area.y, usable_height),
        );
        Rectangle::builder()
            .x(horizontal)
            .y(vertical)
            .width(width)
            .height(height)
            .build()
    }

    fn centred_axis(parent: (i32, i32), dialog_extent: i32, usable: (i32, i32)) -> i32 {
        let (parent_origin, parent_extent) = parent;
        let (usable_origin, usable_extent) = usable;
        let extent = i64::from(parent_extent.max(0));
        let centred = i64::from(parent_origin) + (extent - i64::from(dialog_extent)) / 2;
        let lower = i64::from(usable_origin);
        let upper = i64::from(usable_origin.saturating_add(usable_extent - dialog_extent));
        let clamped = centred.clamp(lower, upper);
        i32::try_from(clamped).unwrap_or(usable_origin)
    }
}
