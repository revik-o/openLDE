use crate::{Colour, ColourScheme};

const LIGHT_SURFACE: Colour = Colour::from_rgba([238, 241, 245, 255]);
const DARK_SURFACE: Colour = Colour::from_rgba([29, 33, 41, 255]);

pub(crate) const fn surface_colour(scheme: ColourScheme) -> Colour {
    if matches!(scheme, ColourScheme::Light) {
        LIGHT_SURFACE
    } else {
        DARK_SURFACE
    }
}
