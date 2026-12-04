use std::path::Path;

use crate::source_file::SourceFile;
use crate::violation::Violation;

pub const SCRIPT_DIRECTORIES: [&str; 2] = ["scripts", ".agents/hooks"];
const SCRIPT_EXTENSIONS: [&str; 3] = ["sh", "bash", "py"];

pub fn is_in_script_directory(root: &Path, path: &Path) -> bool {
    let relative = path.strip_prefix(root).unwrap_or(path);
    SCRIPT_DIRECTORIES
        .iter()
        .any(|directory| relative.starts_with(directory))
}

pub fn is_script(source: &SourceFile) -> bool {
    source.text().starts_with("#!")
        || source
            .relative_path()
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| SCRIPT_EXTENSIONS.contains(&extension))
}

pub fn check_shell_comments(source: &SourceFile) -> Vec<Violation> {
    source
        .text()
        .lines()
        .enumerate()
        .filter(|(position, line)| is_comment_line(*position, line))
        .map(|(position, _)| {
            Violation::builder()
                .path(source.relative_path())
                .line(position + 1)
                .rule("no-comments")
                .message("remove this script comment")
                .build()
        })
        .collect()
}

fn is_comment_line(position: usize, line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with('#') && !(position == 0 && trimmed.starts_with("#!"))
}
