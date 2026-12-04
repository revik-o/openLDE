pub enum BoundaryOutcome<Value> {
    Completed(Value),
    Reset,
}

impl<Value> BoundaryOutcome<Value> {
    pub fn unwrap_or_reset(self, fallback: Value) -> Value {
        match self {
            Self::Completed(value) => value,
            Self::Reset => fallback,
        }
    }
}
