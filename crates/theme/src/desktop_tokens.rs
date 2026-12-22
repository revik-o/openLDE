use crate::surface_colours::surface_colour;
use crate::{Colour, ColourScheme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesktopTokens {
    background: Colour,
}

impl DesktopTokens {
    pub const fn for_scheme(scheme: ColourScheme) -> Self {
        Self {
            background: surface_colour(scheme),
        }
    }

    pub const fn background(&self) -> Colour {
        self.background
    }
}
