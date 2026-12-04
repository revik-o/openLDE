use std::path::Path;

use proc_macro2::Ident;
use syn::{File, Item, Visibility};

use crate::violation::Violation;

pub fn check_public_types(path: &Path, file: &File) -> Vec<Violation> {
    let names = public_type_names(&file.items);
    let listed = names
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    names
        .iter()
        .skip(1)
        .map(|extra| {
            Violation::builder()
                .path(path)
                .line(extra.span().start().line)
                .rule("one-public-type")
                .message(format!(
                    "this file defines the public types {listed}: move `{extra}` to its own file"
                ))
                .build()
        })
        .collect()
}

fn public_type_names(items: &[Item]) -> Vec<Ident> {
    items.iter().flat_map(public_type_names_in).collect()
}

fn public_type_names_in(item: &Item) -> Vec<Ident> {
    match item {
        Item::Struct(definition) if is_public(&definition.vis) => vec![definition.ident.clone()],
        Item::Enum(definition) if is_public(&definition.vis) => vec![definition.ident.clone()],
        Item::Trait(definition) if is_public(&definition.vis) => vec![definition.ident.clone()],
        Item::Union(definition) if is_public(&definition.vis) => vec![definition.ident.clone()],
        Item::Type(definition) if is_public(&definition.vis) => vec![definition.ident.clone()],
        Item::Mod(module) => module
            .content
            .as_ref()
            .map(|(_, items)| public_type_names(items))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn is_public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}
