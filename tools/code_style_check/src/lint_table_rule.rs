use std::fs::read_to_string;
use std::path::{Path, PathBuf};

use toml::{Table, Value, from_str};

use crate::violation::Violation;

pub const REQUIRED_LINTS_PATH: &str = "tools/code_style_check/required_lints.toml";
const MEMBER_DIRECTORIES: [&str; 2] = ["crates", "tools"];
const RULE: &str = "lint-table";

pub fn check_lint_table(root: &Path) -> Result<Vec<Violation>, String> {
    let manifest = read_table(&root.join("Cargo.toml"))?;
    let required = read_table(&root.join(REQUIRED_LINTS_PATH))?;
    let actual_lints = manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("lints"));
    let lints_differ = actual_lints != required.get("lints");
    let aborts = manifest
        .get("profile")
        .and_then(|profiles| profiles.get("release"))
        .and_then(|release| release.get("panic"))
        .and_then(Value::as_str)
        == Some("abort");
    let workspace_problems = [
        lints_differ.then_some(format!(
            "[workspace.lints] differs from {REQUIRED_LINTS_PATH}; rule changes need the human's approval"
        )),
        aborts.then_some(
            "the release profile must keep panic = \"unwind\" for the panic boundaries".to_string(),
        ),
    ];
    let mut violations: Vec<Violation> = workspace_problems
        .into_iter()
        .flatten()
        .map(|message| Violation::at_file_start(Path::new("Cargo.toml"), RULE, message))
        .collect();
    violations.extend(member_violations(root)?);
    Ok(violations)
}

fn member_violations(root: &Path) -> Result<Vec<Violation>, String> {
    let manifests: Vec<PathBuf> = MEMBER_DIRECTORIES
        .iter()
        .filter_map(|directory| root.join(directory).read_dir().ok())
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("Cargo.toml"))
        .filter(|manifest| manifest.is_file())
        .collect();
    manifests
        .iter()
        .map(|manifest| member_violation(root, manifest))
        .collect::<Result<Vec<Option<Violation>>, String>>()
        .map(|found| found.into_iter().flatten().collect())
}

fn member_violation(root: &Path, manifest: &Path) -> Result<Option<Violation>, String> {
    let table = read_table(manifest)?;
    let inherits = table
        .get("lints")
        .and_then(|lints| lints.get("workspace"))
        .and_then(Value::as_bool)
        == Some(true);
    let relative = manifest.strip_prefix(root).unwrap_or(manifest);
    Ok((!inherits).then(|| {
        Violation::at_file_start(
            relative,
            RULE,
            "add `[lints]` with `workspace = true` so the shared rules apply".to_string(),
        )
    }))
}

fn read_table(path: &Path) -> Result<Table, String> {
    let text =
        read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    from_str(&text).map_err(|error| format!("invalid {}: {error}", path.display()))
}
