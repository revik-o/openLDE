use std::iter::once;
use std::path::Path;

use syn::{Error as SyntaxError, parse_file};

use crate::builder_rule::check_builders;
use crate::comment_rule::check_comments;
use crate::dependency_rule::check_dependencies;
use crate::file_length_rule::check_file_length;
use crate::lint_table_rule::check_lint_table;
use crate::module_path_rule::check_module_paths;
use crate::naming_configuration::NamingConfiguration;
use crate::naming_rule::check_naming;
use crate::public_interface_rule::check_public_interfaces;
use crate::public_type_rule::check_public_types;
use crate::shell_comment_rule::{check_shell_comments, is_in_script_directory, is_script};
use crate::source_file::{SourceFile, is_rust_file};
use crate::violation::Violation;

pub fn run_all_checks(root: &Path) -> Result<Vec<Violation>, String> {
    let configuration = NamingConfiguration::load(root)?;
    let rust_sources = SourceFile::collect(root, is_rust_file)?;
    let scripts = SourceFile::collect(root, |path| is_in_script_directory(root, path))?;
    let mut violations: Vec<Violation> = rust_sources
        .iter()
        .flat_map(|source| check_rust_source(source, &configuration))
        .chain(
            scripts
                .iter()
                .filter(|source| is_script(source))
                .flat_map(check_shell_comments),
        )
        .chain(check_dependencies(root)?)
        .chain(check_lint_table(root)?)
        .chain(check_public_interfaces(root)?)
        .collect();
    violations.sort();
    Ok(violations)
}

pub fn check_rust_source(
    source: &SourceFile,
    configuration: &NamingConfiguration,
) -> Vec<Violation> {
    let path = source.relative_path();
    let lexical = check_comments(source)
        .into_iter()
        .chain(check_file_length(source));
    match parse_file(source.text()) {
        Ok(file) => lexical
            .chain(check_naming(path, &file, configuration))
            .chain(check_module_paths(path, &file))
            .chain(check_public_types(path, &file))
            .chain(check_builders(path, &file))
            .collect(),
        Err(error) => lexical.chain(once(parse_violation(path, &error))).collect(),
    }
}

fn parse_violation(path: &Path, error: &SyntaxError) -> Violation {
    Violation::builder()
        .path(path)
        .line(error.span().start().line)
        .rule("parse")
        .message(format!("cannot parse: {error}"))
        .build()
}
