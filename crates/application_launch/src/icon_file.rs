use std::path::PathBuf;

use crate::IconFormat;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IconFile {
    pub path: PathBuf,
    pub format: IconFormat,
}
