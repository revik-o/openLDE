use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use bon::Builder;

use crate::environment_directories::icon_base_directories;
use crate::icon_files::{icon_at_path, icon_in_directory};
use crate::theme_chain::theme_chain;
use crate::{IconFile, IconRequest};

#[derive(Builder, Debug)]
pub struct IconThemes {
    base_directories: Vec<PathBuf>,
    #[builder(into)]
    theme_name: String,
    #[builder(skip)]
    cache: Mutex<HashMap<IconRequest, Option<IconFile>>>,
}

impl IconThemes {
    pub fn from_environment(theme_name: impl Into<String>) -> Self {
        Self::builder()
            .base_directories(icon_base_directories())
            .theme_name(theme_name)
            .build()
    }

    pub fn lookup(&self, request: &IconRequest) -> Option<IconFile> {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        cache
            .entry(request.clone())
            .or_insert_with(|| self.search(request))
            .clone()
    }

    pub fn clear_cache(&self) {
        self.cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    fn search(&self, request: &IconRequest) -> Option<IconFile> {
        let absolute = Path::new(&request.name);
        if absolute.is_absolute() {
            return icon_at_path(absolute);
        }
        theme_chain(&self.base_directories, &self.theme_name)
            .iter()
            .find_map(|theme| theme.lookup(request))
            .or_else(|| self.unthemed(request))
    }

    fn unthemed(&self, request: &IconRequest) -> Option<IconFile> {
        self.base_directories
            .iter()
            .find_map(|directory| icon_in_directory(directory, &request.name))
    }
}
