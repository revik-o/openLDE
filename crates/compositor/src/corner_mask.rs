use std::iter::once;

use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use smithay::utils::{Logical, Physical, Rectangle as SmithayRectangle, Size};

pub(crate) type MaskPiece = (SmithayRectangle<i32, Physical>, f32);

pub(crate) struct CornerMask {
    area: SmithayRectangle<i32, Physical>,
    radius: u16,
}

impl CornerMask {
    pub(crate) fn covering(content: Rectangle, scale: f64) -> Self {
        let area = SmithayRectangle::<i32, Logical>::new(
            (content.x, content.y).into(),
            (content.width, content.height).into(),
        )
        .to_f64()
        .to_physical(scale)
        .to_i32_round::<i32>();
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

    pub(crate) fn pieces(&self) -> impl Iterator<Item = MaskPiece> {
        let mut body = self.area;
        body.size.h -= i32::from(self.radius);
        once((body, 1.0)).chain((0..self.radius).flat_map(|row| self.row_pieces(row)))
    }

    fn row_pieces(&self, row: u16) -> impl Iterator<Item = MaskPiece> {
        let solid = (0..self.radius)
            .find(|column| self.coverage(*column, row) >= 1.0)
            .unwrap_or(self.radius);
        let inset = i32::from(solid);
        let span = self.strip(row, (inset, self.area.size.w - 2 * inset));
        let edges = (0..solid).flat_map(move |column| {
            let coverage = self.coverage(column, row);
            let mirrored = self.area.size.w - 1 - i32::from(column);
            [i32::from(column), mirrored].map(|offset| (self.strip(row, (offset, 1)), coverage))
        });
        once((span, 1.0)).chain(edges.filter(|(_, coverage)| *coverage > 0.0))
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
        let from_centre = |index: u16| radius - f32::from(index) - 0.5;
        let distance = from_centre(column).hypot(from_centre(row));
        (radius + 0.5 - distance).clamp(0.0, 1.0)
    }
}
