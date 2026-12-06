const IGNORED_ONLY: &str = "--ignored";
const INCLUDE_IGNORED: &str = "--include-ignored";

fn carries_ignore(source: &str, name: &str) -> bool {
    let declaration = format!("fn {name}(");
    source
        .lines()
        .zip(source.lines().skip(1))
        .any(|(attribute, next)| {
            attribute.trim_start().starts_with("#[ignore") && next.contains(&declaration)
        })
}

pub fn selected<'name>(
    source: &str,
    names: &[&'name str],
    arguments: &[String],
) -> Vec<&'name str> {
    let filters: Vec<&String> = arguments
        .iter()
        .filter(|argument| !argument.starts_with("--"))
        .collect();
    let only_ignored = arguments.iter().any(|argument| argument == IGNORED_ONLY);
    let include_ignored = arguments.iter().any(|argument| argument == INCLUDE_IGNORED);
    names
        .iter()
        .copied()
        .filter(|name| filters.is_empty() || filters.iter().any(|filter| name.contains(*filter)))
        .filter(|name| include_ignored || carries_ignore(source, name) == only_ignored)
        .collect()
}
