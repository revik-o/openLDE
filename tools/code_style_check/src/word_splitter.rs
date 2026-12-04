use std::iter::once;

pub fn split_words(identifier: &str) -> Vec<String> {
    identifier
        .trim_start_matches("r#")
        .split('_')
        .flat_map(split_camel_case)
        .map(|word| word.to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

fn split_camel_case(part: &str) -> Vec<String> {
    let characters: Vec<char> = part.chars().collect();
    let boundaries = (1..characters.len()).filter(|position| is_boundary(&characters, *position));
    let positions: Vec<usize> = once(0)
        .chain(boundaries)
        .chain(once(characters.len()))
        .collect();
    positions
        .windows(2)
        .filter_map(|pair| match pair {
            [start, end] => characters.get(*start..*end).map(String::from_iter),
            _ => None,
        })
        .collect()
}

fn is_boundary(characters: &[char], position: usize) -> bool {
    let previous = characters.get(position - 1).copied().unwrap_or_default();
    let current = characters.get(position).copied().unwrap_or_default();
    let next_is_lowercase = characters
        .get(position + 1)
        .is_some_and(|next| next.is_lowercase());
    current.is_uppercase()
        && (previous.is_lowercase()
            || previous.is_ascii_digit()
            || (previous.is_uppercase() && next_is_lowercase))
}
