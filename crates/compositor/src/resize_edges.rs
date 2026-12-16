use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use smithay::input::pointer::CursorIcon;
use smithay::utils::{Logical, Point};

const OUTER_BAND: i32 = 8;
const TITLE_BAR_BAND: i32 = 4;
const TOP_BIT: u32 = 1;
const BOTTOM_BIT: u32 = 2;
const LEFT_BIT: u32 = 4;
const RIGHT_BIT: u32 = 8;

#[derive(Clone, Copy)]
pub(crate) struct ResizeEdges {
    pub(crate) horizontal: i32,
    pub(crate) vertical: i32,
}

impl ResizeEdges {
    pub(crate) const BOTH: Self = Self {
        horizontal: 1,
        vertical: 1,
    };

    pub(crate) fn from_bits(bits: u32) -> Option<Self> {
        let direction =
            |before: u32, after: u32| i32::from(bits & after != 0) - i32::from(bits & before != 0);
        Self::moving(
            direction(LEFT_BIT, RIGHT_BIT),
            direction(TOP_BIT, BOTTOM_BIT),
        )
    }

    pub(crate) fn around(
        frame: Rectangle,
        location: Point<f64, Logical>,
        on_title_bar: bool,
    ) -> Option<Self> {
        let point = location.to_i32_floor::<i32>();
        let right = frame.x.saturating_add(frame.width);
        let bottom = frame.y.saturating_add(frame.height);
        let within = |position: i32, start: i32, end: i32| {
            (start.saturating_sub(OUTER_BAND)..end.saturating_add(OUTER_BAND)).contains(&position)
        };
        let outside = !(frame.x..right).contains(&point.x) || !(frame.y..bottom).contains(&point.y);
        let reached = within(point.x, frame.x, right) && within(point.y, frame.y, bottom);
        let radius = TitleBarTokens::for_scheme(ColourScheme::DEFAULT)
            .corner_radius()
            .cast_signed();
        let between_corners =
            (frame.x.saturating_add(radius)..right.saturating_sub(radius)).contains(&point.x);
        if !reached || !(outside || on_title_bar && between_corners) {
            return None;
        }
        Self::moving(
            side(point.x, (frame.x, right)),
            side(point.y, (frame.y.saturating_add(TITLE_BAR_BAND), bottom)),
        )
    }

    pub(crate) fn cursor(self) -> CursorIcon {
        match (self.horizontal, self.vertical) {
            (0, _) => CursorIcon::NsResize,
            (_, 0) => CursorIcon::EwResize,
            (horizontal, vertical) if horizontal == vertical => CursorIcon::NwseResize,
            _ => CursorIcon::NeswResize,
        }
    }

    fn moving(horizontal: i32, vertical: i32) -> Option<Self> {
        (horizontal != 0 || vertical != 0).then_some(Self {
            horizontal,
            vertical,
        })
    }
}

fn side(position: i32, (start, end): (i32, i32)) -> i32 {
    i32::from(position >= end) - i32::from(position < start)
}
