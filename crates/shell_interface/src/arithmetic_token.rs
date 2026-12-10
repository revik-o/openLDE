use std::iter::from_fn;

use crate::arithmetic_operator::ArithmeticOperator;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ArithmeticToken {
    Number(f64),
    Operator(ArithmeticOperator),
    Open,
    Close,
}

impl ArithmeticToken {
    pub(crate) fn read_all(text: &str) -> Option<Vec<Self>> {
        let mut remaining = text.trim_start();
        from_fn(|| (!remaining.is_empty()).then(|| Self::read(&mut remaining))).collect()
    }

    fn read(remaining: &mut &str) -> Option<Self> {
        let (token, rest) =
            Self::split_symbol(remaining).or_else(|| Self::split_number(remaining))?;
        *remaining = rest.trim_start();
        Some(token)
    }

    fn split_symbol(text: &str) -> Option<(Self, &str)> {
        let mut characters = text.chars();
        let token = match characters.next()? {
            '+' => Self::Operator(ArithmeticOperator::Add),
            '-' => Self::Operator(ArithmeticOperator::Subtract),
            '*' => Self::Operator(ArithmeticOperator::Multiply),
            '/' => Self::Operator(ArithmeticOperator::Divide),
            '%' => Self::Operator(ArithmeticOperator::Remainder),
            '^' => Self::Operator(ArithmeticOperator::Power),
            '(' => Self::Open,
            ')' => Self::Close,
            _ => return None,
        };
        Some((token, characters.as_str()))
    }

    fn split_number(text: &str) -> Option<(Self, &str)> {
        let rest = text
            .trim_start_matches(|character: char| character.is_ascii_digit() || character == '.');
        let number = text.strip_suffix(rest)?;
        if number.ends_with('.') {
            return None;
        }
        Some((Self::Number(number.parse().ok()?), rest))
    }
}
