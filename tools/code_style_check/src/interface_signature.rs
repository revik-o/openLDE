use std::iter::once;

use quote::ToTokens;
use syn::{
    File, ImplItem, Item, ItemEnum, ItemImpl, ItemMod, ItemStruct, ItemTrait, ItemType, TraitItem,
    Visibility,
};

const TIGHTENED_SPACING: [(&str, &str); 11] = [
    (":: ", "::"),
    (" ::", "::"),
    (" (", "("),
    ("( ", "("),
    (" )", ")"),
    (" ,", ","),
    (" :", ":"),
    ("& ", "&"),
    (" <", "<"),
    ("< ", "<"),
    (" >", ">"),
];

pub fn interface_lines(file_label: &str, file: &File) -> Vec<String> {
    items_interface(&file.items)
        .into_iter()
        .map(|line| format!("{file_label}: {line}"))
        .collect()
}

fn items_interface(items: &[Item]) -> Vec<String> {
    items.iter().flat_map(item_interface).collect()
}

fn item_interface(item: &Item) -> Vec<String> {
    match item {
        Item::Impl(implementation) if implementation.trait_.is_none() => {
            implementation_interface(implementation)
        }
        Item::Mod(module) if is_public(&module.vis) => module_interface(module),
        Item::Struct(structure) if is_public(&structure.vis) => structure_interface(structure),
        Item::Trait(definition) if is_public(&definition.vis) => trait_interface(definition),
        _ => single_line_interface(item).into_iter().collect(),
    }
}

fn single_line_interface(item: &Item) -> Option<String> {
    match item {
        Item::Fn(function) if is_public(&function.vis) => Some(render(&function.sig)),
        Item::Enum(enumeration) if is_public(&enumeration.vis) => {
            Some(enumeration_interface(enumeration))
        }
        Item::Type(alias) if is_public(&alias.vis) => Some(alias_interface(alias)),
        Item::Const(constant) if is_public(&constant.vis) => Some(format!(
            "const {}: {}",
            constant.ident,
            render(&constant.ty)
        )),
        Item::Static(variable) if is_public(&variable.vis) => Some(format!(
            "static {}: {}",
            variable.ident,
            render(&variable.ty)
        )),
        Item::Use(usage) if is_public(&usage.vis) => Some(format!("use {}", render(&usage.tree))),
        _ => None,
    }
}

fn structure_interface(structure: &ItemStruct) -> Vec<String> {
    let header = format!("struct {}{}", structure.ident, render(&structure.generics));
    let fields: Vec<String> = structure
        .fields
        .iter()
        .enumerate()
        .filter(|(_, field)| is_public(&field.vis))
        .map(|(position, field)| {
            let name = field
                .ident
                .as_ref()
                .map_or_else(|| position.to_string(), ToString::to_string);
            format!("{header}.{name}: {}", render(&field.ty))
        })
        .collect();
    once(header).chain(fields).collect()
}

fn enumeration_interface(enumeration: &ItemEnum) -> String {
    let variants = enumeration
        .variants
        .iter()
        .map(|variant| format!("{}{}", variant.ident, render(&variant.fields)))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "enum {}{} {{ {variants} }}",
        enumeration.ident,
        render(&enumeration.generics)
    )
}

fn trait_interface(definition: &ItemTrait) -> Vec<String> {
    let header = format!("trait {}{}", definition.ident, render(&definition.generics));
    let members: Vec<String> = definition
        .items
        .iter()
        .filter_map(trait_member)
        .map(|member| format!("{header}: {member}"))
        .collect();
    once(header).chain(members).collect()
}

fn trait_member(item: &TraitItem) -> Option<String> {
    match item {
        TraitItem::Fn(function) => Some(render(&function.sig)),
        TraitItem::Type(alias) => Some(format!("type {}", alias.ident)),
        TraitItem::Const(constant) => Some(format!(
            "const {}: {}",
            constant.ident,
            render(&constant.ty)
        )),
        _ => None,
    }
}

fn alias_interface(alias: &ItemType) -> String {
    format!(
        "type {}{} = {}",
        alias.ident,
        render(&alias.generics),
        render(&alias.ty)
    )
}

fn module_interface(module: &ItemMod) -> Vec<String> {
    let nested = module
        .content
        .iter()
        .flat_map(|(_, items)| items_interface(items));
    once(format!("mod {}", module.ident))
        .chain(nested)
        .collect()
}

fn implementation_interface(implementation: &ItemImpl) -> Vec<String> {
    let self_type = render(&implementation.self_ty);
    implementation
        .items
        .iter()
        .filter_map(public_member)
        .map(|member| format!("impl {self_type}: {member}"))
        .collect()
}

fn public_member(item: &ImplItem) -> Option<String> {
    match item {
        ImplItem::Fn(function) if is_public(&function.vis) => Some(render(&function.sig)),
        ImplItem::Const(constant) if is_public(&constant.vis) => Some(format!(
            "const {}: {}",
            constant.ident,
            render(&constant.ty)
        )),
        _ => None,
    }
}

fn is_public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

fn render(tokens: &impl ToTokens) -> String {
    TIGHTENED_SPACING.iter().fold(
        tokens.to_token_stream().to_string(),
        |text, (spaced, tight)| text.replace(spaced, tight),
    )
}
