use openlde_theme::{Colour, ColourScheme, DesktopTokens};

use crate::expected_value::ExpectedValue;
use crate::guest_report::GuestReport;
use crate::step::Step;

#[cfg(test)]
mod tests;

fn colour_text(colour: Colour) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        colour.red(),
        colour.green(),
        colour.blue()
    )
}

fn desktop_background(theme: &str) -> Result<ExpectedValue, String> {
    let scheme = match theme {
        "light" => ColourScheme::Light,
        "dark" => ColourScheme::Dark,
        other => return Err(format!("unsupported theme {other:?}")),
    };
    let background = DesktopTokens::for_scheme(scheme).background();
    Ok(ExpectedValue::Text(colour_text(background)))
}

pub(crate) fn resolve(
    property: &str,
    equals: &ExpectedValue,
    theme: &str,
) -> Result<ExpectedValue, String> {
    match (property, equals) {
        ("frame_uniform_colour", ExpectedValue::Text(name)) if name == "background" => {
            desktop_background(theme)
        }
        _ => Ok(equals.clone()),
    }
}

fn describe(value: &ExpectedValue) -> String {
    match value {
        ExpectedValue::Text(text) => format!("{text:?}"),
        ExpectedValue::Integer(number) => number.to_string(),
        ExpectedValue::Float(number) => number.to_string(),
        ExpectedValue::Boolean(flag) => flag.to_string(),
    }
}

pub(crate) fn describe_step(step: &Step) -> String {
    match step {
        Step::Launch { application } => format!("launch {application}"),
        Step::Wait {
            duration_milliseconds,
        } => format!("wait {duration_milliseconds} ms"),
        Step::Capture { name, .. } => format!("capture {name}"),
        Step::Signal {
            application,
            signal,
        } => format!("signal {signal} to {application}"),
        Step::Expect { property, .. } => format!("expect {property}"),
        Step::TypeText { text } => format!("type text {text:?}"),
        Step::Key { chord } => format!("key {chord}"),
        Step::TouchpadSwipe {
            fingers,
            delta_x,
            delta_y,
            ..
        } => format!("swipe with {fingers} fingers by {delta_x} and {delta_y}"),
    }
}

pub(crate) fn check_step(
    (index, step): (usize, &Step),
    report: &GuestReport,
    theme: &str,
) -> Result<(), String> {
    let Step::Expect {
        property, equals, ..
    } = step
    else {
        return Ok(());
    };
    let expected = resolve(property, equals, theme)?;
    match report.observation(index) {
        Some(actual) if *actual == expected => Ok(()),
        Some(actual) => Err(format!(
            "expected {}, actual {}",
            describe(&expected),
            describe(actual)
        )),
        None => Err("the guest never observed it".to_owned()),
    }
}
