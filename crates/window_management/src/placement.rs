use std::iter::successors;

use bon::Builder;

use crate::{Rectangle, Size};

#[derive(Builder)]
pub struct Placement {
    usable_area: Rectangle,
    cascade_step: i32,
}

impl Placement {
    pub fn place(&self, requested_size: Size, existing_geometries: &[Rectangle]) -> Rectangle {
        let area = self.usable_area;
        let width = requested_size.width.max(0).min(area.width.max(0));
        let height = requested_size.height.max(0).min(area.height.max(0));
        let centred = Rectangle::builder()
            .x(area.x.saturating_add((area.width.max(0) - width) / 2))
            .y(area.y.saturating_add((area.height.max(0) - height) / 2))
            .width(width)
            .height(height)
            .build();
        successors(Some(centred), |current| Some(self.advance(*current)))
            .take(existing_geometries.len().saturating_add(1))
            .find(|rectangle| {
                !existing_geometries
                    .iter()
                    .any(|existing| existing.x == rectangle.x && existing.y == rectangle.y)
            })
            .unwrap_or(centred)
    }

    fn advance(&self, mut rectangle: Rectangle) -> Rectangle {
        let area = self.usable_area;
        let step = self.cascade_step.max(0);
        let next_x = i64::from(rectangle.x) + i64::from(step);
        let next_y = i64::from(rectangle.y) + i64::from(step);
        if next_x + i64::from(rectangle.width) > i64::from(area.x) + i64::from(area.width)
            || next_y + i64::from(rectangle.height) > i64::from(area.y) + i64::from(area.height)
            || next_x > i64::from(i32::MAX)
            || next_y > i64::from(i32::MAX)
        {
            rectangle.x = area.x;
            rectangle.y = area.y;
        } else {
            rectangle.x = rectangle.x.saturating_add(step);
            rectangle.y = rectangle.y.saturating_add(step);
        }
        rectangle
    }
}
