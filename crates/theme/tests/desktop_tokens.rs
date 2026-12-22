use openlde_theme::{Colour, ColourScheme, DesktopTokens};

fn hexadecimal(colour: Colour) -> String {
    format!(
        "#{:02x}{:02x}{:02x}{:02x}",
        colour.red(),
        colour.green(),
        colour.blue(),
        colour.alpha()
    )
}

#[test]
fn desktop_background_has_a_value_for_each_scheme() {
    let seen = [
        ColourScheme::Light,
        ColourScheme::Dark,
        ColourScheme::DEFAULT,
    ]
    .map(|scheme| hexadecimal(DesktopTokens::for_scheme(scheme).background()));

    assert_eq!(
        seen,
        ["#eef1f5ff", "#1d2129ff", "#1d2129ff"],
        "desktop background as #rrggbbaa for the light scheme, the dark scheme and ColourScheme::DEFAULT (dark, ADR-0029)"
    );
}
