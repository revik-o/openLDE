use std::fs::read_to_string;
use std::path::PathBuf;

use bon::Builder;

use crate::icon_files::icon_in_directory;
use crate::ini_document::IniDocument;
use crate::theme_directory::ThemeDirectory;
use crate::{IconFile, IconRequest};

#[derive(Builder, Debug)]
pub(crate) struct IconThemeIndex {
    pub(crate) inherits: Vec<String>,
    roots: Vec<PathBuf>,
    directories: Vec<ThemeDirectory>,
}

impl IconThemeIndex {
    pub(crate) fn load(base_directories: &[PathBuf], theme_name: &str) -> Option<Self> {
        let roots: Vec<PathBuf> = base_directories
            .iter()
            .map(|base| base.join(theme_name))
            .collect();
        let text = roots
            .iter()
            .find_map(|root| read_to_string(root.join("index.theme")).ok())?;
        Some(Self::parse(roots, &text))
    }

    fn parse(roots: Vec<PathBuf>, text: &str) -> Self {
        let document = IniDocument::parse(text);
        let header = document.section("Icon Theme");
        let list = |key: &str| -> Vec<String> {
            header
                .and_then(|section| section.get(key))
                .map(|value| split_list(value))
                .unwrap_or_default()
        };
        let directories = [list("Directories"), list("ScaledDirectories")]
            .concat()
            .iter()
            .filter_map(|path| {
                document
                    .section(path)
                    .and_then(|section| ThemeDirectory::from_section(path, section))
            })
            .collect();
        Self::builder()
            .inherits(list("Inherits"))
            .roots(roots)
            .directories(directories)
            .build()
    }

    pub(crate) fn lookup(&self, request: &IconRequest) -> Option<IconFile> {
        self.directories
            .iter()
            .filter(|directory| directory.matches(request))
            .find_map(|directory| self.icon_in(directory, request))
            .or_else(|| self.closest(request))
    }

    fn closest(&self, request: &IconRequest) -> Option<IconFile> {
        self.directories
            .iter()
            .filter_map(|directory| {
                self.icon_in(directory, request)
                    .map(|file| (directory.distance(request), file))
            })
            .min_by_key(|(distance, _)| *distance)
            .map(|(_, file)| file)
    }

    fn icon_in(&self, directory: &ThemeDirectory, request: &IconRequest) -> Option<IconFile> {
        self.roots
            .iter()
            .find_map(|root| icon_in_directory(&root.join(&directory.path), &request.name))
    }
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}
