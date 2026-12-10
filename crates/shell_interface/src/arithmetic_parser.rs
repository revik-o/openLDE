use std::ops::Neg;

use crate::ArithmeticError;
use crate::arithmetic_operator::{ArithmeticOperator, finite};
use crate::arithmetic_token::ArithmeticToken;

const MAXIMUM_DEPTH: usize = 128;

type Value = Result<f64, ArithmeticError>;

pub(crate) struct ArithmeticParser<'tokens> {
    remaining: &'tokens [ArithmeticToken],
    depth: usize,
}

impl<'tokens> ArithmeticParser<'tokens> {
    pub(crate) fn value_of(tokens: &'tokens [ArithmeticToken]) -> Option<Value> {
        let mut parser = Self {
            remaining: tokens,
            depth: 0,
        };
        let value = parser.sum()?;
        parser.remaining.is_empty().then_some(value)
    }

    fn sum(&mut self) -> Option<Value> {
        let operators = [ArithmeticOperator::Add, ArithmeticOperator::Subtract];
        self.left_associative(&operators, Self::product)
    }

    fn product(&mut self) -> Option<Value> {
        let operators = [
            ArithmeticOperator::Multiply,
            ArithmeticOperator::Divide,
            ArithmeticOperator::Remainder,
        ];
        self.left_associative(&operators, Self::signed)
    }

    fn left_associative(
        &mut self,
        operators: &[ArithmeticOperator],
        operand: fn(&mut Self) -> Option<Value>,
    ) -> Option<Value> {
        let mut value = operand(self)?;
        while let Some(operator) = self.take_operator(operators) {
            value = operator.combine(value, operand(self)?);
        }
        Some(value)
    }

    fn signed(&mut self) -> Option<Value> {
        if self.depth == MAXIMUM_DEPTH {
            return None;
        }
        self.depth += 1;
        let value = if self
            .take_operator(&[ArithmeticOperator::Subtract])
            .is_some()
        {
            self.signed().map(|operand| operand.map(Neg::neg))
        } else {
            self.power()
        };
        self.depth -= 1;
        value
    }

    fn power(&mut self) -> Option<Value> {
        let base = self.primary()?;
        match self.take_operator(&[ArithmeticOperator::Power]) {
            Some(operator) => Some(operator.combine(base, self.signed()?)),
            None => Some(base),
        }
    }

    fn primary(&mut self) -> Option<Value> {
        match self.take()? {
            ArithmeticToken::Number(number) => Some(finite(number)),
            ArithmeticToken::Open => {
                let value = self.sum()?;
                (self.take()? == ArithmeticToken::Close).then_some(value)
            }
            ArithmeticToken::Operator(_) | ArithmeticToken::Close => None,
        }
    }

    fn take(&mut self) -> Option<ArithmeticToken> {
        let (&token, rest) = self.remaining.split_first()?;
        self.remaining = rest;
        Some(token)
    }

    fn take_operator(&mut self, accepted: &[ArithmeticOperator]) -> Option<ArithmeticOperator> {
        let (&token, rest) = self.remaining.split_first()?;
        let ArithmeticToken::Operator(operator) = token else {
            return None;
        };
        accepted.contains(&operator).then(|| {
            self.remaining = rest;
            operator
        })
    }
}
