mod support;

use support::lines_of;

#[test]
fn reports_every_public_type_after_the_first() {
    let text = "pub struct First;\npub enum Second {}\nstruct Private;\npub(crate) struct Internal;\npub trait Third {}\n";
    assert_eq!(lines_of("one-public-type", text), vec![2, 5]);
}

#[test]
fn reports_structures_with_three_fields_and_no_builder() {
    let text = "struct Small {\n    first: u8,\n    second: u8,\n}\nstruct Large {\n    first: u8,\n    second: u8,\n    third: u8,\n}\nstruct Tuple(u8, u8, u8);\n";
    assert_eq!(lines_of("builder-style", text), vec![5, 10]);
}

#[test]
fn accepts_structures_that_derive_a_builder() {
    let text = "#[derive(Debug, Builder)]\nstruct Large {\n    first: u8,\n    second: u8,\n    third: u8,\n}\n#[derive(bon::Builder)]\nstruct Other(u8, u8, u8);\n";
    assert!(lines_of("builder-style", text).is_empty());
}

#[test]
fn reports_files_longer_than_three_hundred_lines() {
    let long_text = "const VALUE: u8 = 1;\n".repeat(301);
    let exact_text = "const VALUE: u8 = 1;\n".repeat(300);
    assert_eq!(lines_of("file-length", &long_text), vec![301]);
    assert!(lines_of("file-length", &exact_text).is_empty());
}
