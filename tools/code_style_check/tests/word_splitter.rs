use code_style_check::word_splitter::split_words;

#[test]
fn splits_snake_case_camel_case_and_acronyms() {
    assert_eq!(split_words("render_ctx"), vec!["render", "ctx"]);
    assert_eq!(split_words("WindowMgr"), vec!["window", "mgr"]);
    assert_eq!(split_words("XDGSurface"), vec!["xdg", "surface"]);
    assert_eq!(
        split_words("parseHTTPResponse"),
        vec!["parse", "http", "response"]
    );
    assert_eq!(split_words("MAXIMUM_LINES"), vec!["maximum", "lines"]);
    assert_eq!(split_words("r#type"), vec!["type"]);
    assert_eq!(split_words("gpu2_buffer"), vec!["gpu2", "buffer"]);
}
