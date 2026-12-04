use std::collections::BTreeSet;
use std::fs::{read_dir, read_to_string};
use std::path::Path;

use syn::parse_file;

use crate::interface_signature::interface_lines;
use crate::source_file::{SourceFile, is_rust_file};
use crate::violation::Violation;

pub const CRATES_DIRECTORY: &str = "crates";
pub const CRATE_PAGES_DIRECTORY: &str = "docs/architecture/crates";
pub const BLOCK_START: &str = "```public-interface";
const BLOCK_END: &str = "```";
const RULE: &str = "crate-page";

pub fn check_public_interfaces(root: &Path) -> Result<Vec<Violation>, String> {
    crate_directories(root)?
        .iter()
        .map(|crate_directory| check_crate(root, crate_directory))
        .collect::<Result<Vec<Option<Violation>>, String>>()
        .map(|violations| violations.into_iter().flatten().collect())
}

pub fn crate_directories(root: &Path) -> Result<Vec<String>, String> {
    let crates_path = root.join(CRATES_DIRECTORY);
    let entries = read_dir(&crates_path)
        .map_err(|error| format!("cannot list {}: {error}", crates_path.display()))?;
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().join("Cargo.toml").is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    Ok(names)
}

pub fn expected_interface(root: &Path, crate_directory: &str) -> Result<Vec<String>, String> {
    let source_root = root
        .join(CRATES_DIRECTORY)
        .join(crate_directory)
        .join("src");
    let lines: BTreeSet<String> = SourceFile::collect(&source_root, is_rust_file)?
        .iter()
        .flat_map(file_interface)
        .collect();
    Ok(lines.into_iter().collect())
}

fn file_interface(source: &SourceFile) -> Vec<String> {
    let label = source.relative_path().to_string_lossy().replace('\\', "/");
    parse_file(source.text())
        .map(|file| interface_lines(&label, &file))
        .unwrap_or_default()
}

fn check_crate(root: &Path, crate_directory: &str) -> Result<Option<Violation>, String> {
    let page_path = Path::new(CRATE_PAGES_DIRECTORY).join(format!("{crate_directory}.md"));
    let expected: BTreeSet<String> = expected_interface(root, crate_directory)?
        .into_iter()
        .collect();
    let documented = read_to_string(root.join(&page_path))
        .ok()
        .and_then(|page| documented_interface(&page));
    let problem = match documented {
        None => Some(format!("missing page or {BLOCK_START} block")),
        Some(listed) if listed != expected => Some(difference_message(&expected, &listed)),
        Some(_) => None,
    };
    Ok(problem.map(|message| {
        Violation::builder()
            .path(page_path)
            .line(1)
            .rule(RULE)
            .message(format!(
                "{message}; the public interface of `{crate_directory}` changed, so update this page; `cargo run -q -p code_style_check -- --print-interface {crate_directory}` prints the block"
            ))
            .build()
    }))
}

fn documented_interface(page: &str) -> Option<BTreeSet<String>> {
    let mut lines = page.lines().skip_while(|line| line.trim() != BLOCK_START);
    lines.next()?;
    Some(
        lines
            .take_while(|line| line.trim() != BLOCK_END)
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect(),
    )
}

fn difference_message(expected: &BTreeSet<String>, listed: &BTreeSet<String>) -> String {
    let undocumented: Vec<&String> = expected.difference(listed).collect();
    let stale: Vec<&String> = listed.difference(expected).collect();
    format!("undocumented: {undocumented:?}; stale: {stale:?}")
}
