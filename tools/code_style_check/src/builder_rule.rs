use std::path::Path;

use syn::punctuated::Punctuated;
use syn::visit::{Visit, visit_file, visit_item_struct};
use syn::{Attribute, File, ItemStruct, Path as SyntaxPath, Token};

use crate::violation::Violation;

pub const MINIMUM_BUILDER_FIELDS: usize = 3;

#[derive(Default)]
pub struct BuilderCollector {
    structures_without_builder: Vec<ItemStruct>,
}

impl<'ast> Visit<'ast> for BuilderCollector {
    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        if node.fields.len() >= MINIMUM_BUILDER_FIELDS && !derives_builder(&node.attrs) {
            self.structures_without_builder.push(node.clone());
        }
        visit_item_struct(self, node);
    }
}

pub fn check_builders(path: &Path, file: &File) -> Vec<Violation> {
    let mut collector = BuilderCollector::default();
    visit_file(&mut collector, file);
    collector
        .structures_without_builder
        .iter()
        .map(|structure| {
            let name = &structure.ident;
            Violation::builder()
                .path(path)
                .line(name.span().start().line)
                .rule("builder-style")
                .message(format!(
                    "struct `{name}` has {} fields: add `use bon::Builder;` and `#[derive(Builder)]`, then build it with `{name}::builder()`",
                    structure.fields.len()
                ))
                .build()
        })
        .collect()
}

fn derives_builder(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("derive"))
        .filter_map(|attribute| {
            attribute
                .parse_args_with(Punctuated::<SyntaxPath, Token![,]>::parse_terminated)
                .ok()
        })
        .flatten()
        .any(|derived| {
            derived
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "Builder")
        })
}
