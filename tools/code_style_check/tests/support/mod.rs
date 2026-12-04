use std::path::Path;

use code_style_check::check_run::check_rust_source;
use code_style_check::naming_configuration::NamingConfiguration;
use code_style_check::source_file::SourceFile;
use code_style_check::violation::Violation;

const TEST_NAMING: &str =
    "[denied_words]\nctx = \"context\"\nmgr = \"manager\"\nbtn = \"button\"\nfmt = \"format\"\n";

pub fn violations_of(rule: &str, text: &str) -> Vec<Violation> {
    let configuration = NamingConfiguration::parse(TEST_NAMING).unwrap_or_default();
    let source = SourceFile::new(Path::new("example.rs"), text);
    check_rust_source(&source, &configuration)
        .into_iter()
        .filter(|violation| violation.rule() == rule)
        .collect()
}

pub fn lines_of(rule: &str, text: &str) -> Vec<usize> {
    violations_of(rule, text)
        .iter()
        .map(Violation::line)
        .collect()
}
