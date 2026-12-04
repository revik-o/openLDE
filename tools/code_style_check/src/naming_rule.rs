use std::collections::BTreeSet;
use std::path::Path;

use proc_macro2::Ident;
use syn::File;

use crate::name_collector::NameCollector;
use crate::naming_configuration::NamingConfiguration;
use crate::violation::Violation;
use crate::word_splitter::split_words;

pub fn check_naming(
    path: &Path,
    file: &File,
    configuration: &NamingConfiguration,
) -> Vec<Violation> {
    NameCollector::collect(file)
        .iter()
        .filter_map(|identifier| {
            abbreviation_message(identifier, configuration).map(|message| (identifier, message))
        })
        .map(|(identifier, message)| {
            Violation::builder()
                .path(path)
                .line(identifier.span().start().line)
                .rule("full-names")
                .message(message)
                .build()
        })
        .collect()
}

fn abbreviation_message(identifier: &Ident, configuration: &NamingConfiguration) -> Option<String> {
    let name = identifier.to_string();
    let replacements: BTreeSet<String> = split_words(&name)
        .iter()
        .filter_map(|word| {
            configuration
                .replacement_for(word)
                .map(|replacement| format!("`{word}` -> `{replacement}`"))
        })
        .collect();
    (!replacements.is_empty()).then(|| {
        let listed: Vec<String> = replacements.into_iter().collect();
        format!("`{name}` is abbreviated: {}", listed.join(", "))
    })
}
