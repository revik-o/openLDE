mod support;

use support::lines_of;

#[test]
fn reports_line_and_block_comments() {
    let text = "fn main() {\n    let value = 1; // trailing\n    /* block */\n}\n";
    assert_eq!(lines_of("no-comments", text), vec![2, 3]);
}

#[test]
fn reports_documentation_comments_and_attributes() {
    let text = "/// outer\nfn first() {}\n#[doc = \"hidden\"]\nfn second() {}\nmod inner {\n    #![doc = \"inner\"]\n}\n";
    assert_eq!(lines_of("no-comments", text), vec![1, 3, 6]);
}

#[test]
fn ignores_comment_markers_inside_strings_and_the_shebang() {
    let text = "#!/usr/bin/env run-cargo-script\nfn main() {\n    let url = \"https://example.org\";\n    let marker = \"/* not a comment */\";\n}\n";
    assert!(lines_of("no-comments", text).is_empty());
}
