#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecuteError {
    MissingExecute,
    UnterminatedQuote,
}
