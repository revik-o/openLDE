use openlde_theme::{Colour, ColourScheme, TitleBarTokens};

pub(crate) fn background_colour() -> [u8; 4] {
    let background = TitleBarTokens::for_scheme(ColourScheme::Light).background();
    [Colour::red, Colour::green, Colour::blue, Colour::alpha].map(|channel| channel(&background))
}
