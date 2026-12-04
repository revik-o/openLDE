use std::fs::read_to_string;
use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

const SKIPPED_TOP_LEVEL_DIRECTORIES: [&str; 5] =
    ["target", ".git", ".tools", "app-refs", "node_modules"];

pub struct SourceFile {
    relative_path: PathBuf,
    text: String,
}

impl SourceFile {
    pub fn new(relative_path: impl Into<PathBuf>, text: impl Into<String>) -> Self {
        Self {
            relative_path: relative_path.into(),
            text: text.into(),
        }
    }

    pub fn collect(root: &Path, accepts: impl Fn(&Path) -> bool) -> Result<Vec<Self>, String> {
        WalkDir::new(root)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|entry| !is_skipped_directory(entry))
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_file())
            .filter(|entry| accepts(entry.path()))
            .map(|entry| Self::load(root, entry.path()))
            .collect()
    }

    fn load(root: &Path, path: &Path) -> Result<Self, String> {
        let text = read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let relative_path = path.strip_prefix(root).unwrap_or(path);
        Ok(Self::new(relative_path, text))
    }

    pub fn relative_path(&self) -> &Path {
        &self.relative_path
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn line_at(&self, offset: usize) -> usize {
        self.text
            .get(..offset)
            .map_or(0, |prefix| prefix.matches('\n').count())
            + 1
    }
}

fn is_skipped_directory(entry: &DirEntry) -> bool {
    entry.depth() == 1
        && entry.file_type().is_dir()
        && entry
            .file_name()
            .to_str()
            .is_some_and(|name| SKIPPED_TOP_LEVEL_DIRECTORIES.contains(&name))
}

pub fn is_rust_file(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
}
