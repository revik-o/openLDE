use evdev::KeyCode;

use crate::input_script_error::InputScriptError;
use crate::key_names::named_key;

const PLAIN_PUNCTUATION: [(char, &str); 14] = [
    (' ', "space"),
    ('\n', "enter"),
    ('\t', "tab"),
    ('-', "minus"),
    ('=', "equal"),
    ('[', "leftbrace"),
    (']', "rightbrace"),
    (';', "semicolon"),
    ('\'', "apostrophe"),
    ('`', "grave"),
    ('\\', "backslash"),
    (',', "comma"),
    ('.', "dot"),
    ('/', "slash"),
];

const SHIFTED_PUNCTUATION: [(char, &str); 21] = [
    ('!', "1"),
    ('@', "2"),
    ('#', "3"),
    ('$', "4"),
    ('%', "5"),
    ('^', "6"),
    ('&', "7"),
    ('*', "8"),
    ('(', "9"),
    (')', "0"),
    ('_', "minus"),
    ('+', "equal"),
    ('{', "leftbrace"),
    ('}', "rightbrace"),
    (':', "semicolon"),
    ('"', "apostrophe"),
    ('~', "grave"),
    ('|', "backslash"),
    ('<', "comma"),
    ('>', "dot"),
    ('?', "slash"),
];

pub(crate) struct CharacterKey {
    pub(crate) key: KeyCode,
    pub(crate) shifted: bool,
}

fn punctuation_name(table: &[(char, &'static str)], character: char) -> Option<&'static str> {
    table
        .iter()
        .find_map(|(candidate, name)| (*candidate == character).then_some(*name))
}

fn key_description(character: char) -> Option<(String, bool)> {
    if character.is_ascii_alphanumeric() {
        let shifted = character.is_ascii_uppercase();
        return Some((character.to_string(), shifted));
    }
    punctuation_name(&PLAIN_PUNCTUATION, character)
        .map(|name| (name.to_owned(), false))
        .or_else(|| {
            punctuation_name(&SHIFTED_PUNCTUATION, character).map(|name| (name.to_owned(), true))
        })
}

pub(crate) fn character_key(character: char) -> Result<CharacterKey, InputScriptError> {
    let unmapped = || InputScriptError::UnmappedCharacter(character);
    let (name, shifted) = key_description(character).ok_or_else(unmapped)?;
    named_key(&name)
        .map(|key| CharacterKey { key, shifted })
        .map_err(|_| unmapped())
}
