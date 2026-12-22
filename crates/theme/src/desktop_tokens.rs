use crate::{Colour, ColourScheme};

const LIGHT_BACKGROUND: Colour = Colour::from_rgba([238, 241, 245, 255]);
const DARK_BACKGROUND: Colour = Colour::from_rgba([29, 33, 41, 255]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesktopTokens {
    background: Colour,
}

impl DesktopTokens {
    pub const fn for_scheme(scheme: ColourScheme) -> Self {
        let background = match scheme {
            ColourScheme::Light => LIGHT_BACKGROUND,
            ColourScheme::Dark => DARK_BACKGROUND,
        };
        Self { background }
    }

    pub const fn background(&self) -> Colour {
        self.background
    }
}
