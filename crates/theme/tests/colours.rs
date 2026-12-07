use openlde_theme::{ColourScheme, ColourToken};
use serde_json::{Value, from_str};

const LIGHT_SOURCE: &str = include_str!("../../../app-refs/json/Theme Light.json");
const DARK_SOURCE: &str = include_str!("../../../app-refs/json/Theme Dark.json");

fn schemes() -> [(ColourScheme, &'static str); 2] {
    [
        (ColourScheme::Light, LIGHT_SOURCE),
        (ColourScheme::Dark, DARK_SOURCE),
    ]
}

fn channel(value: &Value, key: &str) -> Option<f64> {
    Some((value.get(key)?.as_f64()? * 255.0).round())
}

fn variable_colour(variable: &Value) -> Option<(String, [f64; 4])> {
    let name = variable.get("name")?.as_str()?.to_owned();
    let modes = variable.get("resolvedValuesByMode")?.as_object()?;
    let value = modes.values().next()?.get("resolvedValue")?;
    let channels = ["r", "g", "b", "a"].map(|key| channel(value, key));
    let [Some(red), Some(green), Some(blue), Some(alpha)] = channels else {
        return None;
    };
    Some((name, [red, green, blue, alpha]))
}

fn is_colour_variable(variable: &Value) -> bool {
    variable.get("type").and_then(Value::as_str) == Some("COLOR")
}

type DesignColour = (String, [f64; 4]);

fn design_colours(source: &str) -> Option<Vec<DesignColour>> {
    let document: Value = from_str(source).ok()?;
    document
        .get("variables")?
        .as_array()?
        .iter()
        .filter(|variable| is_colour_variable(variable))
        .map(variable_colour)
        .collect()
}

fn design_names(source: &str) -> Option<Vec<String>> {
    let mut names: Vec<String> = design_colours(source)?
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    names.sort();
    Some(names)
}

fn token_named(name: &str) -> Option<ColourToken> {
    ColourToken::ALL
        .into_iter()
        .find(|token| token.design_name() == name)
}

fn token_channels(token: ColourToken, scheme: ColourScheme) -> [f64; 4] {
    let colour = token.colour(scheme);
    [colour.red(), colour.green(), colour.blue(), colour.alpha()].map(f64::from)
}

fn same_channel(left: f64, right: f64) -> bool {
    (left - right).abs() < 0.5
}

fn mismatch(scheme: ColourScheme, name: &str, expected: [f64; 4]) -> Option<String> {
    let Some(token) = token_named(name) else {
        return Some(format!("{scheme:?} {name}: no token has this design name"));
    };
    let actual = token_channels(token, scheme);
    let equal = actual
        .iter()
        .zip(expected)
        .all(|(left, right)| same_channel(*left, right));
    (!equal).then(|| {
        format!("{scheme:?} {name}: token {token:?} is {actual:?}, design is {expected:?}")
    })
}

fn alpha_of_token(name: &str, scheme: ColourScheme) -> Option<f64> {
    token_named(name).map(|token| token_channels(token, scheme)[3])
}

fn alpha_of_design(name: &str, source: &str) -> Option<f64> {
    design_colours(source)?
        .into_iter()
        .find(|(candidate, _)| candidate == name)
        .map(|(_, channels)| channels[3])
}

fn alpha_matches(actual: Option<f64>, expected: f64) -> bool {
    actual.is_some_and(|alpha| same_channel(alpha, expected))
}

#[test]
#[ignore = "T-2001: failing until implemented"]
fn every_colour_variable_in_the_design_json_has_an_equal_token() {
    let mut problems: Vec<String> = Vec::new();
    for (scheme, source) in schemes() {
        let colours = design_colours(source).expect("theme JSON must hold colour variables");
        problems.extend(
            colours
                .iter()
                .filter_map(|(name, expected)| mismatch(scheme, name, *expected)),
        );
        problems.extend(
            ColourToken::ALL
                .into_iter()
                .filter(|token| !colours.iter().any(|(name, _)| name == token.design_name()))
                .map(|token| format!("{scheme:?} token {token:?} has no design variable")),
        );
    }
    assert!(
        problems.is_empty(),
        "tokens must equal the design exports:\n{}",
        problems.join("\n")
    );
}

#[test]
#[ignore = "T-2001: failing until implemented"]
fn every_light_token_has_a_dark_counterpart() {
    let light = design_names(LIGHT_SOURCE).expect("light theme JSON must hold colour variables");
    let dark = design_names(DARK_SOURCE).expect("dark theme JSON must hold colour variables");
    assert_eq!(
        light, dark,
        "both design files must name the same variables"
    );
    let mut token_names: Vec<String> = ColourToken::ALL
        .into_iter()
        .map(|token| token.design_name().to_owned())
        .collect();
    token_names.sort();
    assert_eq!(
        token_names, light,
        "ColourToken::ALL must cover every design variable exactly once"
    );
}

#[test]
#[ignore = "T-2001: failing until implemented"]
fn translucent_tokens_keep_their_alpha() {
    for (scheme, source) in schemes() {
        for name in ["surface/popover", "surface/scrim"] {
            let expected = alpha_of_design(name, source).expect("design alpha must exist");
            assert!(
                expected < 255.0,
                "{scheme:?} {name} must be translucent in the design, found {expected}"
            );
            let actual = alpha_of_token(name, scheme);
            assert!(
                alpha_matches(actual, expected),
                "{scheme:?} {name} must keep its rounded alpha: token {actual:?}, design {expected}"
            );
        }
        let popover = alpha_of_token("surface/popover", scheme);
        assert!(
            alpha_matches(popover, 199.0),
            "{scheme:?} surface/popover alpha 0.78 rounds to 199, token has {popover:?}"
        );
    }
}
