use crate::arithmetic_operator::ArithmeticOperator;
use crate::arithmetic_parser::ArithmeticParser;
use crate::arithmetic_token::ArithmeticToken;
use crate::{ArithmeticError, ArithmeticResult};

pub struct ArithmeticQuery {
    outcome: Result<f64, ArithmeticError>,
}

impl ArithmeticQuery {
    pub fn from_text(text: &str) -> Option<Self> {
        let tokens = ArithmeticToken::read_all(text)?;
        if !asks_for_a_calculation(&tokens) {
            return None;
        }
        let outcome = ArithmeticParser::value_of(&tokens)?;
        Some(Self { outcome })
    }

    pub fn evaluate(&self) -> Result<ArithmeticResult, ArithmeticError> {
        self.outcome.map(ArithmeticResult)
    }
}

fn asks_for_a_calculation(tokens: &[ArithmeticToken]) -> bool {
    let numbers = tokens
        .iter()
        .filter(|token| matches!(token, ArithmeticToken::Number(_)))
        .count();
    let minus_before_parenthesis = [
        ArithmeticToken::Operator(ArithmeticOperator::Subtract),
        ArithmeticToken::Open,
    ];
    numbers > 1
        || tokens
            .windows(2)
            .any(|pair| pair == minus_before_parenthesis)
}
