#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfigurationProblem {
    InvalidValue {
        line: usize,
        key: String,
        message: String,
    },
    UnknownKey {
        line: usize,
        key: String,
    },
    Unreadable {
        message: String,
    },
    Syntax {
        line: usize,
        message: String,
    },
}
