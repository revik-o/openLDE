const GROUP_HEADER: &str = "[Desktop Entry]";

pub(crate) fn desktop_entry_pairs(text: &str) -> Option<Vec<(String, String)>> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != GROUP_HEADER);
    lines.next()?;
    Some(
        lines
            .take_while(|line| !line.starts_with('['))
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
            .collect(),
    )
}
