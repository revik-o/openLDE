use std::path::Path;

use quote::ToTokens;
use syn::visit::{Visit, visit_file, visit_macro, visit_path};
use syn::{Attribute, File, ItemUse, Macro, Path as SyntaxPath, Visibility};

use crate::macro_expressions::macro_expressions;
use crate::violation::Violation;

const PRIMITIVE_TYPES: [&str; 17] = [
    "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64",
    "i128", "isize", "f32", "f64",
];

#[derive(Default)]
pub struct ModulePathCollector {
    offending_paths: Vec<SyntaxPath>,
}

impl<'ast> Visit<'ast> for ModulePathCollector {
    fn visit_attribute(&mut self, _node: &'ast Attribute) {}

    fn visit_item_use(&mut self, _node: &'ast ItemUse) {}

    fn visit_visibility(&mut self, _node: &'ast Visibility) {}

    fn visit_path(&mut self, node: &'ast SyntaxPath) {
        if is_module_qualified(node) {
            self.offending_paths.push(node.clone());
        }
        visit_path(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        visit_macro(self, node);
        macro_expressions(node)
            .iter()
            .for_each(|expression| self.visit_expr(expression));
    }
}

pub fn check_module_paths(path: &Path, file: &File) -> Vec<Violation> {
    let mut collector = ModulePathCollector::default();
    visit_file(&mut collector, file);
    collector
        .offending_paths
        .iter()
        .map(|offending| {
            let written = offending.to_token_stream().to_string().replace(' ', "");
            Violation::builder()
                .path(path)
                .line(offending.segments.first().map_or(0, |segment| segment.ident.span().start().line))
                .rule("no-paths")
                .message(format!("`{written}` is a module path: import the item with `use` and write its own name"))
                .build()
        })
        .collect()
}

fn is_module_qualified(path: &SyntaxPath) -> bool {
    path.leading_colon.is_some()
        || (path.segments.len() > 1
            && path
                .segments
                .first()
                .is_some_and(|segment| starts_with_module(&segment.ident.to_string())))
}

fn starts_with_module(name: &str) -> bool {
    !PRIMITIVE_TYPES.contains(&name)
        && name
            .trim_start_matches("r#")
            .chars()
            .next()
            .is_some_and(char::is_lowercase)
}
