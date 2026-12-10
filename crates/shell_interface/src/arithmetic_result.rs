use std::ops::Range;

const MANTISSA_DECIMALS: usize = 11;
const PLAIN_EXPONENTS: Range<isize> = -6..15;

pub struct ArithmeticResult(pub(crate) f64);

impl ArithmeticResult {
    pub fn display(&self) -> String {
        if self.0 == 0.0 {
            return "0".to_owned();
        }
        let scientific = format!("{:.MANTISSA_DECIMALS$e}", self.0);
        scientific
            .split_once('e')
            .and_then(|(mantissa, exponent)| Some((mantissa, exponent.parse().ok()?)))
            .map(|(mantissa, exponent)| {
                if PLAIN_EXPONENTS.contains(&exponent) {
                    plain(&scientific, exponent)
                } else {
                    format!("{}e{exponent:+}", without_trailing_zeros(mantissa))
                }
            })
            .unwrap_or(scientific)
    }
}

fn plain(scientific: &str, exponent: isize) -> String {
    let decimals = MANTISSA_DECIMALS.saturating_add_signed(-exponent);
    let rounded: f64 = scientific.parse().unwrap_or_default();
    without_trailing_zeros(&format!("{rounded:.decimals$}")).to_owned()
}

fn without_trailing_zeros(number: &str) -> &str {
    if number.contains('.') {
        number.trim_end_matches('0').trim_end_matches('.')
    } else {
        number
    }
}
