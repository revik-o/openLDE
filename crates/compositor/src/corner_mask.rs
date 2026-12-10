use std::iter::once;

use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use smithay::utils::{Logical, Physical, Point, Rectangle as SmithayRectangle, Size};

use crate::physical_area::physical_area;

pub(crate) type MaskPiece = (SmithayRectangle<i32, Physical>, f32);

pub(crate) struct CornerMask {
    area: SmithayRectangle<i32, Physical>,
    radius: u16,
}

impl CornerMask {
    pub(crate) fn covering(content: Rectangle, scale: f64) -> Self {
        let area = physical_area(content, scale);
        let radius = TitleBarTokens::for_scheme(ColourScheme::DEFAULT)
            .corner_radius()
            .cast_signed();
        let scaled = Size::<i32, Logical>::from((radius, radius))
            .to_f64()
            .to_physical(scale)
            .to_i32_round::<i32>();
        let fitting = scaled.w.min(area.size.w / 2).min(area.size.h);
        Self {
            area,
            radius: u16::try_from(fitting).unwrap_or_default(),
        }
    }

    pub(crate) fn square(frame: Rectangle, scale: f64) -> Self {
        Self {
            area: physical_area(frame, scale),
            radius: 0,
        }
    }

    pub(crate) fn area(&self) -> SmithayRectangle<i32, Physical> {
        self.area
    }

    pub(crate) fn covers_above_bottom_corners(&self, pixel: Point<i32, Physical>) -> bool {
        self.covers_in_row(pixel, self.area.loc.y + self.area.size.h - 1 - pixel.y)
    }

    pub(crate) fn covers_below_top_corners(&self, pixel: Point<i32, Physical>) -> bool {
        self.covers_in_row(pixel, pixel.y - self.area.loc.y)
    }

    fn covers_in_row(&self, pixel: Point<i32, Physical>, row: i32) -> bool {
        let from_left = pixel.x - self.area.loc.x;
        let column = from_left.min(self.area.size.w - 1 - from_left);
        let steps = |index: i32| u16::try_from(index).unwrap_or(u16::MAX);
        self.area.contains(pixel) && self.coverage(steps(column), steps(row)) > 0.0
    }

    pub(crate) fn solid_areas(&self) -> impl Iterator<Item = SmithayRectangle<i32, Physical>> {
        let radius = i32::from(self.radius);
        let mut middle = self.area;
        middle.loc.y += radius;
        middle.size.h = (middle.size.h - 2 * radius).max(0);
        once(middle).chain((0..self.radius).flat_map(|row| {
            let bottom = self.solid_span(row, self.solid_start(row));
            let mut top = bottom;
            top.loc.y = self.area.loc.y + i32::from(row);
            [top, bottom]
        }))
    }

    pub(crate) fn pieces(&self) -> impl Iterator<Item = MaskPiece> {
        let mut body = self.area;
        body.size.h -= i32::from(self.radius);
        once((body, 1.0)).chain((0..self.radius).flat_map(|row| self.row_pieces(row)))
    }

    fn row_pieces(&self, row: u16) -> impl Iterator<Item = MaskPiece> {
        let solid = self.solid_start(row);
        let span = self.solid_span(row, solid);
        let edges = (0..solid).flat_map(move |column| {
            let coverage = self.coverage(column, row);
            let mirrored = self.area.size.w - 1 - i32::from(column);
            [i32::from(column), mirrored].map(|offset| (self.strip(row, (offset, 1)), coverage))
        });
        once((span, 1.0)).chain(edges.filter(|(_, coverage)| *coverage > 0.0))
    }

    fn solid_start(&self, row: u16) -> u16 {
        (0..self.radius)
            .find(|column| self.coverage(*column, row) >= 1.0)
            .unwrap_or(self.radius)
    }

    fn solid_span(&self, row: u16, start: u16) -> SmithayRectangle<i32, Physical> {
        let inset = i32::from(start);
        self.strip(row, (inset, self.area.size.w - 2 * inset))
    }

    fn strip(&self, row: u16, (offset, width): (i32, i32)) -> SmithayRectangle<i32, Physical> {
        let bottom = self.area.loc.y + self.area.size.h;
        SmithayRectangle::new(
            (self.area.loc.x + offset, bottom - 1 - i32::from(row)).into(),
            (width, 1).into(),
        )
    }

    fn coverage(&self, column: u16, row: u16) -> f32 {
        let radius = f32::from(self.radius);
        let from_centre = |index: u16| (radius - f32::from(index) - 0.5).max(0.0);
        let distance = from_centre(column).hypot(from_centre(row));
        (radius + 0.5 - distance).clamp(0.0, 1.0)
    }
}
