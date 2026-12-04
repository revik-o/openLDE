use proc_macro2::Ident;
use syn::visit::{
    Visit, visit_const_param, visit_field, visit_file, visit_impl_item_const, visit_impl_item_type,
    visit_item_const, visit_item_enum, visit_item_impl, visit_item_mod, visit_item_static,
    visit_item_struct, visit_item_trait, visit_item_type, visit_item_union, visit_pat_ident,
    visit_signature, visit_trait_item_const, visit_trait_item_type, visit_type_param,
    visit_use_rename, visit_variant,
};
use syn::{
    ConstParam, Field, File, ImplItemConst, ImplItemType, ItemConst, ItemEnum, ItemImpl, ItemMod,
    ItemStatic, ItemStruct, ItemTrait, ItemType, ItemUnion, Macro, PatIdent, Signature,
    TraitItemConst, TraitItemType, TypeParam, UseRename, Variant,
};

use crate::macro_expressions::macro_expressions;

macro_rules! record_definition {
    ($method:ident, $node_type:ty, $recorder:ident) => {
        fn $method(&mut self, node: &'ast $node_type) {
            self.$recorder(&node.ident);
            $method(self, node);
        }
    };
}

#[derive(Default)]
pub struct NameCollector {
    names: Vec<Ident>,
    inside_trait_implementation: bool,
}

impl NameCollector {
    pub fn collect(file: &File) -> Vec<Ident> {
        let mut collector = Self::default();
        visit_file(&mut collector, file);
        collector.names
    }

    fn record(&mut self, identifier: &Ident) {
        self.names.push(identifier.clone());
    }

    fn record_unless_dictated_by_trait(&mut self, identifier: &Ident) {
        if !self.inside_trait_implementation {
            self.record(identifier);
        }
    }
}

impl<'ast> Visit<'ast> for NameCollector {
    record_definition!(visit_signature, Signature, record_unless_dictated_by_trait);
    record_definition!(
        visit_impl_item_type,
        ImplItemType,
        record_unless_dictated_by_trait
    );
    record_definition!(
        visit_impl_item_const,
        ImplItemConst,
        record_unless_dictated_by_trait
    );
    record_definition!(visit_pat_ident, PatIdent, record);
    record_definition!(visit_item_struct, ItemStruct, record);
    record_definition!(visit_item_enum, ItemEnum, record);
    record_definition!(visit_variant, Variant, record);
    record_definition!(visit_item_const, ItemConst, record);
    record_definition!(visit_item_static, ItemStatic, record);
    record_definition!(visit_item_mod, ItemMod, record);
    record_definition!(visit_item_trait, ItemTrait, record);
    record_definition!(visit_item_type, ItemType, record);
    record_definition!(visit_item_union, ItemUnion, record);
    record_definition!(visit_trait_item_const, TraitItemConst, record);
    record_definition!(visit_trait_item_type, TraitItemType, record);
    record_definition!(visit_type_param, TypeParam, record);
    record_definition!(visit_const_param, ConstParam, record);

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let outer = self.inside_trait_implementation;
        self.inside_trait_implementation = node.trait_.is_some();
        visit_item_impl(self, node);
        self.inside_trait_implementation = outer;
    }

    fn visit_field(&mut self, node: &'ast Field) {
        if let Some(identifier) = &node.ident {
            self.record(identifier);
        }
        visit_field(self, node);
    }

    fn visit_use_rename(&mut self, node: &'ast UseRename) {
        self.record(&node.rename);
        visit_use_rename(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        macro_expressions(node)
            .iter()
            .for_each(|expression| self.visit_expr(expression));
    }
}
