use openlde_theme::{ColourScheme, Shadow, ShadowTokens};

pub(crate) fn window_shadow(focused: bool) -> Shadow {
    let tokens = ShadowTokens::for_scheme(ColourScheme::DEFAULT);
    if focused {
        tokens.focused()
    } else {
        tokens.unfocused()
    }
}
