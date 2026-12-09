use openlde_theme::{Colour, ColourScheme, TitleBarTokens};
use serde_json::{Value, from_str};

fn variable_colour(document: &Value, name: &str) -> Option<[f64; 4]> {
    let variables = document.get("variables")?.as_array()?;
    let variable = variables
        .iter()
        .find(|item| item.get("name").and_then(Value::as_str) == Some(name))?;
    let modes = variable.get("resolvedValuesByMode")?.as_object()?;
    let value = modes.values().next()?.get("resolvedValue")?;
    let channel = |key| Some((value.get(key)?.as_f64()? * 255.0).round());
    Some([channel("r")?, channel("g")?, channel("b")?, channel("a")?])
}

fn channels(colour: Colour) -> [f64; 4] {
    [colour.red(), colour.green(), colour.blue(), colour.alpha()].map(f64::from)
}

#[test]
fn title_bar_colours_equal_the_surface_titlebar_variables() {
    let schemes = [
        (
            ColourScheme::Light,
            include_str!("../../../app-refs/json/Theme Light.json"),
        ),
        (
            ColourScheme::Dark,
            include_str!("../../../app-refs/json/Theme Dark.json"),
        ),
    ];
    for (scheme, source) in schemes {
        let document: Value = from_str(source).expect("theme JSON must parse");
        let tokens = TitleBarTokens::for_scheme(scheme);
        let colours = [
            ("surface/titlebar", tokens.background()),
            ("text/primary", tokens.title_text()),
            ("icon/default", tokens.button_glyph()),
            ("surface/hover", tokens.button_hover_background()),
            ("status/danger", tokens.close_hover_background()),
        ];
        for (name, actual) in colours {
            let expected = variable_colour(&document, name).expect("design colour must exist");
            let actual = channels(actual);
            assert!(
                actual
                    .iter()
                    .zip(expected)
                    .all(|(channel, design)| (channel - design).abs() < 0.5),
                "{scheme:?} {name} must match the design: actual {actual:?}, expected {expected:?}"
            );
        }
    }
}

#[test]
fn title_bar_height_matches_the_telegram_window_svg() {
    for scheme in [ColourScheme::Light, ColourScheme::Dark] {
        let tokens = TitleBarTokens::for_scheme(scheme);
        assert_eq!(
            (
                tokens.height(),
                tokens.button_diameter(),
                tokens.button_spacing(),
                tokens.corner_radius()
            ),
            (28, 12, 20, 5),
            "{scheme:?} title bar height, button diameter, spacing and corner radius must match ADR-0028 and ADR-0032"
        );
    }
}

#[test]
fn default_scheme_is_dark() {
    assert_eq!(
        ColourScheme::DEFAULT,
        ColourScheme::Dark,
        "the default colour scheme must be dark (ADR-0029)"
    );
}
