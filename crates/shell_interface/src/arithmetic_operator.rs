use crate::ArithmeticError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArithmeticOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Power,
}

impl ArithmeticOperator {
    pub(crate) fn combine(
        self,
        left: Result<f64, ArithmeticError>,
        right: Result<f64, ArithmeticError>,
    ) -> Result<f64, ArithmeticError> {
        left.and_then(|left| right.and_then(|right| self.apply(left, right)))
    }

    fn apply(self, left: f64, right: f64) -> Result<f64, ArithmeticError> {
        if matches!(self, Self::Divide | Self::Remainder) && right == 0.0 {
            return Err(ArithmeticError::DivisionByZero);
        }
        finite(match self {
            Self::Add => left + right,
            Self::Subtract => left - right,
            Self::Multiply => left * right,
            Self::Divide => left / right,
            Self::Remainder => left % right,
            Self::Power => left.powf(right),
        })
    }
}

pub(crate) fn finite(value: f64) -> Result<f64, ArithmeticError> {
    value
        .is_finite()
        .then_some(value)
        .ok_or(ArithmeticError::OutOfRange)
}
