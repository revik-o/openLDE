use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{Expr, Macro, Token};

pub fn macro_expressions(invocation: &Macro) -> Vec<Expr> {
    Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(invocation.tokens.clone())
        .map(|expressions| expressions.into_iter().collect())
        .unwrap_or_default()
}
