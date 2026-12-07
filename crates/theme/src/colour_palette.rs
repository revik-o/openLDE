use crate::{Colour, ColourScheme};

#[derive(Clone, Copy, Debug)]
pub(crate) struct ColourPalette {
    light: Colour,
    dark: Colour,
}

impl ColourPalette {
    pub(crate) const fn new(light: [u8; 4], dark: [u8; 4]) -> Self {
        Self {
            light: Colour::from_rgba(light),
            dark: Colour::from_rgba(dark),
        }
    }

    pub(crate) const fn for_scheme(self, scheme: ColourScheme) -> Colour {
        match scheme {
            ColourScheme::Light => self.light,
            ColourScheme::Dark => self.dark,
        }
    }
}
