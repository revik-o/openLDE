use std::collections::{BTreeMap, BTreeSet};
use std::fs::read_to_string;
use std::path::Path;
use std::process::Command;

use bon::Builder;
use serde::Deserialize;
use serde_json::from_slice;
use toml::from_str;

use crate::violation::Violation;

pub const ALLOWED_DEPENDENCIES_PATH: &str = "tools/code_style_check/allowed_dependencies.toml";
const RULE: &str = "crate-dependencies";

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize, Builder)]
struct Package {
    name: String,
    manifest_path: String,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize, Builder)]
struct Dependency {
    name: String,
    path: Option<String>,
    kind: Option<String>,
}

#[derive(Deserialize)]
struct AllowedDependencies {
    allowed: BTreeMap<String, BTreeSet<String>>,
    #[serde(default)]
    allowed_for_tests: BTreeMap<String, BTreeSet<String>>,
}

impl AllowedDependencies {
    fn permits(&self, package: &str, dependency: &Dependency) -> bool {
        let listed = |table: &BTreeMap<String, BTreeSet<String>>| {
            table
                .get(package)
                .is_some_and(|names| names.contains(&dependency.name))
        };
        let only_for_tests = dependency.kind.as_deref() == Some("dev");
        listed(&self.allowed) || (only_for_tests && listed(&self.allowed_for_tests))
    }
}

pub fn check_dependencies(root: &Path) -> Result<Vec<Violation>, String> {
    let allowed = load_allowed(root)?;
    let metadata = workspace_metadata(root)?;
    Ok(metadata
        .packages
        .iter()
        .flat_map(|package| package_violations(root, package, &allowed))
        .collect())
}

fn load_allowed(root: &Path) -> Result<AllowedDependencies, String> {
    let path = root.join(ALLOWED_DEPENDENCIES_PATH);
    let text = read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    from_str(&text).map_err(|error| format!("invalid {ALLOWED_DEPENDENCIES_PATH}: {error}"))
}

fn workspace_metadata(root: &Path) -> Result<Metadata, String> {
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    from_slice(&output.stdout).map_err(|error| format!("cannot parse cargo metadata: {error}"))
}

fn package_violations(
    root: &Path,
    package: &Package,
    allowed: &AllowedDependencies,
) -> Vec<Violation> {
    let manifest = Path::new(&package.manifest_path);
    let manifest = manifest.strip_prefix(root).unwrap_or(manifest);
    if !allowed.allowed.contains_key(&package.name) {
        return vec![Violation::at_file_start(
            manifest,
            RULE,
            format!(
                "package `{}` is missing from {ALLOWED_DEPENDENCIES_PATH}",
                package.name
            ),
        )];
    }
    package
        .dependencies
        .iter()
        .filter(|dependency| {
            dependency.path.is_some() && !allowed.permits(&package.name, dependency)
        })
        .map(|dependency| {
            Violation::at_file_start(
                manifest,
                RULE,
                format!(
                    "`{}` may not depend on `{}`; the allowed graph is {ALLOWED_DEPENDENCIES_PATH}",
                    package.name, dependency.name
                ),
            )
        })
        .collect()
}
