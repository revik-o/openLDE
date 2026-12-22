use openlde_theme::{Colour, ColourScheme, DesktopTokens};

pub(crate) fn background_colour() -> [u8; 4] {
    let background = DesktopTokens::for_scheme(ColourScheme::DEFAULT).background();
    [Colour::red, Colour::green, Colour::blue, Colour::alpha].map(|channel| channel(&background))
}
