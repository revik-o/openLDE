use openlde_theme::{DockMetrics, MetricToken};
use serde_json::{Value, from_str};

const METRICS_SOURCE: &str = include_str!("../../../app-refs/json/Metrics.json");
const DOCK_PANEL_SOURCE: &str = include_str!("../../../app-refs/svg/Dock panel.svg");

fn float_variables(source: &str) -> Option<Vec<(String, f64)>> {
    let document: Value = from_str(source).ok()?;
    document
        .get("variables")?
        .as_array()?
        .iter()
        .filter(|variable| variable.get("type").and_then(Value::as_str) == Some("FLOAT"))
        .map(float_variable)
        .collect()
}

fn float_variable(variable: &Value) -> Option<(String, f64)> {
    let name = variable.get("name")?.as_str()?.to_owned();
    let modes = variable.get("resolvedValuesByMode")?.as_object()?;
    let value = modes.values().next()?.get("resolvedValue")?.as_f64()?;
    Some((name, value))
}

fn mismatch(name: &str, expected: f64) -> Option<String> {
    let Some(token) = MetricToken::ALL
        .into_iter()
        .find(|candidate| candidate.design_name() == name)
    else {
        return Some(format!("{name}: no token has this design name"));
    };
    let actual = f64::from(token.logical_pixels());
    ((actual - expected).abs() >= 0.5)
        .then(|| format!("{name}: token {token:?} is {actual}, design is {expected}"))
}

fn first_rectangle_attribute(source: &str, attribute: &str) -> Option<u32> {
    let start = source.find("<rect")?;
    let tag = source.get(start..)?.split('>').next()?;
    let marker = format!(" {attribute}=\"");
    let value = tag.split(marker.as_str()).nth(1)?;
    value.split('"').next()?.parse().ok()
}

#[test]
#[ignore = "T-2002: failing until implemented"]
fn every_variable_in_metrics_json_has_an_equal_token() {
    let variables = float_variables(METRICS_SOURCE).expect("Metrics.json must hold variables");
    assert_eq!(
        variables.len(),
        11,
        "Metrics.json holds eleven FLOAT variables"
    );
    let mut problems: Vec<String> = variables
        .iter()
        .filter_map(|(name, expected)| mismatch(name, *expected))
        .collect();
    problems.extend(
        MetricToken::ALL
            .into_iter()
            .filter(|token| {
                !variables
                    .iter()
                    .any(|(name, _)| name == token.design_name())
            })
            .map(|token| format!("token {token:?} has no design variable")),
    );
    assert!(
        problems.is_empty(),
        "tokens must equal the design export:\n{}",
        problems.join("\n")
    );
}

#[test]
#[ignore = "T-2002: failing until implemented"]
fn dock_height_matches_the_dock_panel_svg() {
    let height = first_rectangle_attribute(DOCK_PANEL_SOURCE, "height")
        .expect("the first rect of the dock panel must have a height");
    let radius = first_rectangle_attribute(DOCK_PANEL_SOURCE, "rx")
        .expect("the first rect of the dock panel must have an rx");
    assert_eq!(
        DockMetrics::DEFAULT.height,
        height,
        "dock height must equal the panel rectangle height"
    );
    assert_eq!(
        DockMetrics::DEFAULT.corner_radius,
        radius,
        "dock corner radius must equal the panel rectangle rx"
    );
}
