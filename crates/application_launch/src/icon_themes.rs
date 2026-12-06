use std::path::PathBuf;

use bon::Builder;

use crate::{IconFile, IconRequest};

#[derive(Builder, Debug)]
pub struct IconThemes {
    base_directories: Vec<PathBuf>,
    #[builder(into)]
    theme_name: String,
}

impl IconThemes {
    pub fn lookup(&self, request: &IconRequest) -> Option<IconFile> {
        let _ = (&self.base_directories, &self.theme_name, request);
        None
    }

    pub fn clear_cache(&self) {}
}
