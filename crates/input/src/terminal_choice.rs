use std::env::split_paths;
use std::ffi::{OsStr, OsString};
use std::fs::metadata;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use bon::Builder;

const CANDIDATES: [&str; 6] = [
    "foot",
    "alacritty",
    "kitty",
    "konsole",
    "gnome-terminal",
    "xterm",
];
const EXECUTE_BITS: u32 = 0o111;

#[derive(Builder, Clone, Debug, Eq, PartialEq)]
pub struct TerminalChoice {
    #[builder(required)]
    preferred: Option<OsString>,
    search_path: OsString,
}

impl TerminalChoice {
    pub fn program(&self) -> Option<PathBuf> {
        self.preferred
            .as_deref()
            .into_iter()
            .chain(CANDIDATES.map(OsStr::new))
            .find_map(|name| self.installed(name))
    }

    fn installed(&self, name: &OsStr) -> Option<PathBuf> {
        split_paths(&self.search_path)
            .map(|directory| directory.join(name))
            .find(|program| is_executable_file(program))
    }
}

fn is_executable_file(program: &Path) -> bool {
    metadata(program)
        .is_ok_and(|found| found.is_file() && found.permissions().mode() & EXECUTE_BITS != 0)
}
