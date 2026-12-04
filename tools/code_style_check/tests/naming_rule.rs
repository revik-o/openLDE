mod support;

use support::{lines_of, violations_of};

#[test]
fn reports_abbreviated_words_in_every_kind_of_definition() {
    let text = "struct WindowMgr {\n    btn_label: u8,\n}\nfn render_ctx(ctx_value: u8) {\n    let ctx = ctx_value;\n}\nuse std::fmt::Result as FmtResult;\n";
    assert_eq!(lines_of("full-names", text), vec![1, 2, 4, 4, 5, 7]);
}

#[test]
fn suggests_the_full_word() {
    let violations = violations_of("full-names", "fn open_ctx() {}\n");
    let message = violations
        .first()
        .map(|violation| violation.message().to_string());
    assert_eq!(
        message.as_deref(),
        Some("`open_ctx` is abbreviated: `ctx` -> `context`")
    );
}

#[test]
fn skips_names_dictated_by_an_implemented_trait() {
    let text = "use std::fmt::{Display, Formatter, Result};\nstruct Name;\nimpl Display for Name {\n    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {\n        write!(formatter, \"name\")\n    }\n}\n";
    assert!(lines_of("full-names", text).is_empty());
}

#[test]
fn checks_parameters_inside_trait_implementations() {
    let text = "impl Clone for Name {\n    fn clone(&self) -> Self {\n        let ctx = 1;\n        Self\n    }\n}\n";
    assert_eq!(lines_of("full-names", text), vec![3]);
}
