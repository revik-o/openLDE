use std::fs::read_to_string;
use std::io::Result as InputOutputResult;
use std::path::Path;

const SPAWN: &str = concat!("Command", "::new(");
const STANDARD_ERROR_IS_SET: [&str; 3] = [
    ".stderr(",
    "CapturedProcess::start(",
    "CapturedProcess::start_with_drain_delay(",
];
const TEST_BINARY_AGAIN: &str = "current_exe()";

fn bound_name(head: &str) -> Option<&str> {
    let declaration = head.trim().strip_prefix("let ")?.strip_suffix(" =")?;
    Some(declaration.trim_start_matches("mut "))
}

fn spawn_without_standard_error(statement: &str, next: Option<&&str>) -> Option<String> {
    let (before, rest) = statement.split_once(SPAWN)?;
    let head = before.rsplit_once("{\n").map_or(before, |(_, head)| head);
    let configured =
        bound_name(head).and_then(|name| next.filter(|next| next.trim_start().starts_with(name)));
    let command = [head, rest, configured.map_or("", |next| next)].concat();
    let accepted = STANDARD_ERROR_IS_SET
        .iter()
        .chain([&TEST_BINARY_AGAIN])
        .any(|mark| command.contains(mark));
    let argument = rest.lines().next().unwrap_or_default();
    (!accepted).then(|| format!("{SPAWN}{argument}"))
}

pub fn spawns_without_standard_error(file: &Path) -> InputOutputResult<Vec<String>> {
    let source = read_to_string(file)?;
    let statements: Vec<_> = source
        .split(';')
        .flat_map(|part| part.split("}\n"))
        .collect();
    Ok(statements
        .iter()
        .enumerate()
        .filter_map(|(index, statement)| {
            spawn_without_standard_error(statement, statements.get(index + 1))
        })
        .map(|spawn| format!("{}: {spawn}", file.display()))
        .collect())
}
