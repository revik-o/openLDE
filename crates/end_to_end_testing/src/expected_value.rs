use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ExpectedValue {
    Text(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
}
