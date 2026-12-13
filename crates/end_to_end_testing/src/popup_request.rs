use bon::Builder;

use crate::{Anchor, Colour, ConstraintAdjustment, Gravity, Rectangle};

#[derive(Builder)]
pub struct PopupRequest {
    anchor_rectangle: Rectangle,
    #[builder(with = |width: u32, height: u32| (width, height))]
    size: (u32, u32),
    #[builder(default)]
    anchor: Anchor,
    #[builder(default)]
    gravity: Gravity,
    #[builder(default)]
    constraint_adjustment: ConstraintAdjustment,
    #[builder(default)]
    grab: bool,
    #[builder(default = Colour::opaque(240, 200, 20))]
    colour: Colour,
    window_geometry: Option<Rectangle>,
}

impl PopupRequest {
    pub fn anchor_rectangle(&self) -> Rectangle {
        self.anchor_rectangle
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn anchor(&self) -> Anchor {
        self.anchor
    }

    pub fn gravity(&self) -> Gravity {
        self.gravity
    }

    pub fn constraint_adjustment(&self) -> ConstraintAdjustment {
        self.constraint_adjustment
    }

    pub fn grab(&self) -> bool {
        self.grab
    }

    pub fn colour(&self) -> Colour {
        self.colour
    }

    pub fn window_geometry(&self) -> Option<Rectangle> {
        self.window_geometry
    }
}
