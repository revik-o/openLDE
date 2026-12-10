use std::hint::black_box;
use std::time::{Duration, Instant};

use openlde_shell_interface::{ArithmeticError, ArithmeticQuery};
use proptest::prelude::*;

const OPERATOR: &str = "[-+*/%^]";

const BRIEF_RESULTS: &[(&str, &str)] = &[
    ("2*4", "8"),
    (" 2 * 4 ", "8"),
    ("2+3*4", "14"),
    ("(2+3)*4", "20"),
    ("-2^2", "-4"),
    ("2^3^2", "512"),
    ("7%3", "1"),
    ("-(3-5)", "2"),
    ("0.1+0.2", "0.3"),
    ("1/3", "0.333333333333"),
    ("10/4", "2.5"),
    ("2^50", "1.12589990684e+15"),
];

const RULE_RESULTS: &[(&str, &str)] = &[
    ("10-2-3", "5"),
    ("100/10/5", "2"),
    ("2*7%4", "2"),
    ("2*-3", "-6"),
    (".5+.5", "1"),
    ("-(2)", "-2"),
    ("-(0)", "0"),
    ("0*-1", "0"),
    ("1/10^6", "0.000001"),
    ("1/10^12", "1e-12"),
    ("10^15", "1e+15"),
    ("0-10^15", "-1e+15"),
];

const NEGATIVE_EXPONENTS: &[(&str, &str)] =
    &[("2^-1", "0.5"), ("2^-2^2", "0.0625"), ("-2^-1", "-0.5")];

const HUNDRED_CHARACTERS: &str = "((((12.5+7)*(3-1))/(4+(2^3-5)))*((9%4)+(8/(1+3)))-((6.25*4)-(2^(1+1))))*(((15-5)/(2+3))+0.5)+1111111";

const NOT_EXPRESSIONS: &[&str] = &[
    "firefox",
    "2048",
    "7zip",
    "2*",
    "(2+3",
    "2**3",
    "2 3",
    "",
    "   ",
    "2.5",
    "-2",
    "(2)",
    "2+3)",
    "()",
    "+",
    "2+firefox",
    "1,5+1",
    "1,000+1",
    "1.2.3+1",
];

const FAILURES: &[(&str, ArithmeticError)] = &[
    ("1/0", ArithmeticError::DivisionByZero),
    ("5%0", ArithmeticError::DivisionByZero),
    ("1/(2-2)", ArithmeticError::DivisionByZero),
    ("10^400", ArithmeticError::OutOfRange),
    ("1/10^400", ArithmeticError::OutOfRange),
    ("10^400-10^400", ArithmeticError::OutOfRange),
    ("0^(0-1)", ArithmeticError::OutOfRange),
    ("(0-8)^(1/3)", ArithmeticError::OutOfRange),
];

fn shown(text: &str) -> Option<String> {
    let result = ArithmeticQuery::from_text(text)?.evaluate().ok()?;
    Some(result.display())
}

fn failure(text: &str) -> Option<ArithmeticError> {
    ArithmeticQuery::from_text(text)?.evaluate().err()
}

#[test]
fn evaluates_precedence_parentheses_and_unary_minus() {
    let cases = || BRIEF_RESULTS.iter().chain(RULE_RESULTS);
    let actual: Vec<_> = cases().map(|&(text, _)| (text, shown(text))).collect();
    let expected: Vec<_> = cases()
        .map(|&(text, display)| (text, Some(display.to_owned())))
        .collect();
    assert_eq!(actual, expected, "(text, shown result) pairs differ");
}

#[test]
fn names_and_partial_input_are_not_expressions() {
    let accepted: Vec<_> = NOT_EXPRESSIONS
        .iter()
        .filter(|text| ArithmeticQuery::from_text(text).is_some())
        .collect();
    assert!(
        accepted.is_empty(),
        "these texts must not be expressions: {accepted:?}"
    );
    for unfinished in ["(".repeat(100_000), "-".repeat(100_000)] {
        assert!(
            ArithmeticQuery::from_text(&unfinished).is_none(),
            "a very long unfinished text must not be an expression"
        );
    }
    assert_any_text_is_read_without_panic();
}

fn assert_any_text_is_read_without_panic() {
    proptest!(|(text in "(?s).*", typed in "[0-9a-z.,+*/%^() -]{0,100}")| {
        let _ = ArithmeticQuery::from_text(&text);
        let _ = ArithmeticQuery::from_text(&typed);
    });
}

#[test]
fn division_by_zero_is_an_error_not_a_panic() {
    let actual: Vec<_> = FAILURES
        .iter()
        .map(|&(text, _)| (text, failure(text)))
        .collect();
    let expected: Vec<_> = FAILURES
        .iter()
        .map(|&(text, error)| (text, Some(error)))
        .collect();
    assert_eq!(actual, expected, "(text, error) pairs differ");
    assert_eq!(
        failure(&format!("{}+1", "9".repeat(400))),
        Some(ArithmeticError::OutOfRange),
        "a number too large for f64 is out of range"
    );
    assert_very_deep_expressions_do_not_crash();
    assert_any_accepted_expression_evaluates();
}

fn assert_very_deep_expressions_do_not_crash() {
    let nested = format!("{}1+1{}", "-(".repeat(100_000), ")".repeat(100_000));
    let powers = format!("{}1", "1^".repeat(100_000));
    for text in [nested, powers] {
        let _ = ArithmeticQuery::from_text(&text)
            .as_ref()
            .map(ArithmeticQuery::evaluate);
    }
}

fn number() -> impl Strategy<Value = String> {
    "(0|[0-9]{1,15}(\\.[0-9]{1,15})?|\\.[0-9]{1,6})"
}

fn operand() -> impl Strategy<Value = String> {
    number().prop_recursive(4, 32, 2, |inner| {
        prop_oneof![
            (inner.clone(), OPERATOR, inner.clone())
                .prop_map(|(left, operator, right)| format!("{left}{operator}({right})")),
            (inner.clone(), OPERATOR, number())
                .prop_map(|(left, operator, right)| format!("{left}{operator}{right}")),
            inner.prop_map(|operand| format!("-({operand})")),
        ]
    })
}

fn expression() -> impl Strategy<Value = String> {
    (operand(), OPERATOR, number())
        .prop_map(|(left, operator, right)| format!("{left}{operator}{right}"))
}

fn is_well_formed(display: &str) -> bool {
    let mantissa = display.split('e').next().unwrap_or_default();
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let trailing_zero = mantissa.contains('.') && mantissa.ends_with('0');
    digits.trim_matches('0').len() <= 12
        && !trailing_zero
        && !mantissa.ends_with('.')
        && display != "-0"
        && display.parse::<f64>().is_ok_and(f64::is_finite)
}

fn assert_any_accepted_expression_evaluates() {
    proptest!(|(text in expression())| {
        let query = ArithmeticQuery::from_text(&text);
        prop_assert!(query.is_some(), "{text} is an expression");
        if let Some(Ok(result)) = query.as_ref().map(ArithmeticQuery::evaluate) {
            let display = result.display();
            prop_assert!(is_well_formed(&display), "{text} shows {display}");
        }
    });
}

#[test]
#[ignore = "T-2056: failing until implemented"]
fn negative_exponent_is_allowed() {
    let actual: Vec<_> = NEGATIVE_EXPONENTS
        .iter()
        .map(|&(text, _)| (text, shown(text)))
        .collect();
    let expected: Vec<_> = NEGATIVE_EXPONENTS
        .iter()
        .map(|&(text, display)| (text, Some(display.to_owned())))
        .collect();
    assert_eq!(actual, expected, "(text, shown result) pairs differ");
}

fn time_to_show(text: &str) -> Duration {
    let started = Instant::now();
    let display = black_box(shown(black_box(text)));
    let elapsed = started.elapsed();
    assert!(display.is_some(), "{text} must show a result");
    elapsed
}

#[test]
#[ignore = "T-2056: failing until implemented"]
fn a_hundred_character_expression_takes_under_a_millisecond() {
    assert_eq!(HUNDRED_CHARACTERS.chars().count(), 100);
    let fastest = (0..20).map(|_| time_to_show(HUNDRED_CHARACTERS)).min();
    assert!(
        fastest.is_some_and(|time| time < Duration::from_millis(1)),
        "the fastest of 20 repetitions took {fastest:?}, the limit is 1 ms"
    );
}
