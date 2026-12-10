use crate::{ArithmeticError, ArithmeticResult};

pub struct ArithmeticQuery;

impl ArithmeticQuery {
    pub fn from_text(_text: &str) -> Option<Self> {
        Some(Self)
    }

    pub fn evaluate(&self) -> Result<ArithmeticResult, ArithmeticError> {
        Ok(ArithmeticResult)
    }
}
