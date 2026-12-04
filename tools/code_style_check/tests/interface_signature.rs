use code_style_check::interface_signature::interface_lines;
use syn::parse_file;

#[test]
fn renders_public_items_and_skips_private_ones() {
    let text = "pub struct Theme {\n    pub name: String,\n    hidden: u8,\n}\nimpl Theme {\n    pub fn new(name: &str) -> Self { todo() }\n    fn private(&self) {}\n}\npub enum Scheme { Light, Dark }\nfn private_function() {}\npub fn load(path: &Path) -> Result<Vec<u8>, String> { todo() }\nimpl Display for Theme {}\n";
    let file = parse_file(text).expect("example parses");
    assert_eq!(
        interface_lines("theme.rs", &file),
        vec![
            "theme.rs: struct Theme",
            "theme.rs: struct Theme.name: String",
            "theme.rs: impl Theme: fn new(name: &str) -> Self",
            "theme.rs: enum Scheme { Light, Dark }",
            "theme.rs: fn load(path: &Path) -> Result<Vec<u8>, String>",
        ]
    );
}
