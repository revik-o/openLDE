use crate::{Colour, ColourScheme};

const LIGHT_SURFACE: [u8; 4] = [238, 241, 245, 255];
const DARK_SURFACE: [u8; 4] = [29, 33, 41, 255];

pub(crate) const fn surface_colour(scheme: ColourScheme) -> Colour {
    let channels = match scheme {
        ColourScheme::Light => LIGHT_SURFACE,
        ColourScheme::Dark => DARK_SURFACE,
    };
    Colour::from_rgba(channels)
}
