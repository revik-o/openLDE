use code_style_check::shell_comment_rule::check_shell_comments;
use code_style_check::source_file::SourceFile;
use code_style_check::violation::Violation;

#[test]
fn reports_comment_lines_but_not_the_shebang() {
    let source = SourceFile::new(
        "scripts/check",
        "#!/usr/bin/env bash\n# explain\nset -eu\n  # indented\necho \"#not\"\n",
    );
    let lines: Vec<usize> = check_shell_comments(&source)
        .iter()
        .map(Violation::line)
        .collect();
    assert_eq!(lines, vec![2, 4]);
}
