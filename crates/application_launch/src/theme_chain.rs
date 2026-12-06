use std::path::PathBuf;

use bon::Builder;

use crate::icon_theme_index::IconThemeIndex;

const FALLBACK_THEME: &str = "hicolor";

pub(crate) fn theme_chain(base_directories: &[PathBuf], theme_name: &str) -> Vec<IconThemeIndex> {
    let mut chain = ThemeChain::builder()
        .base_directories(base_directories.to_vec())
        .visited(Vec::new())
        .themes(Vec::new())
        .build();
    chain.collect(theme_name);
    chain.collect(FALLBACK_THEME);
    chain.themes
}

#[derive(Builder)]
struct ThemeChain {
    base_directories: Vec<PathBuf>,
    visited: Vec<String>,
    themes: Vec<IconThemeIndex>,
}

impl ThemeChain {
    fn collect(&mut self, theme_name: &str) {
        if self.visited.iter().any(|visited| visited == theme_name) {
            return;
        }
        self.visited.push(theme_name.to_owned());
        let Some(index) = IconThemeIndex::load(&self.base_directories, theme_name) else {
            return;
        };
        let parents = index.inherits.clone();
        self.themes.push(index);
        parents.iter().for_each(|parent| self.collect(parent));
    }
}
