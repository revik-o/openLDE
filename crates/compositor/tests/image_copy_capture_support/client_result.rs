use std::error::Error;

pub type ClientResult<Value> = Result<Value, Box<dyn Error>>;
