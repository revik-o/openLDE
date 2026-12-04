use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};

use crate::source_file::SourceFile;
use crate::violation::Violation;

type LexedToken = (usize, usize, TokenKind);

const RULE: &str = "no-comments";

pub fn check_comments(source: &SourceFile) -> Vec<Violation> {
    let tokens = lexed_tokens(source.text());
    let comments = tokens
        .iter()
        .filter(|(_, _, kind)| is_comment(*kind))
        .map(|(offset, _, _)| violation_at(source, *offset, "remove this comment"));
    let significant: Vec<LexedToken> = tokens
        .iter()
        .copied()
        .filter(|(_, _, kind)| is_significant(*kind))
        .collect();
    let documentation = significant
        .windows(3)
        .filter(|window| is_documentation_attribute(source.text(), window))
        .filter_map(|window| window.first())
        .map(|(offset, _, _)| violation_at(source, *offset, "remove this doc attribute"));
    comments.chain(documentation).collect()
}

fn lexed_tokens(text: &str) -> Vec<LexedToken> {
    let start = strip_shebang(text).unwrap_or_default();
    let body = text.get(start..).unwrap_or_default();
    tokenize(body, FrontmatterAllowed::No)
        .scan(start, |offset, token| {
            let length = usize::try_from(token.len).unwrap_or_default();
            let token_start = *offset;
            *offset += length;
            Some((token_start, length, token.kind))
        })
        .collect()
}

fn is_comment(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
    )
}

fn is_significant(kind: TokenKind) -> bool {
    !is_comment(kind) && !matches!(kind, TokenKind::Whitespace | TokenKind::Bang)
}

fn is_documentation_attribute(text: &str, window: &[LexedToken]) -> bool {
    match window {
        [
            (_, _, TokenKind::Pound),
            (_, _, TokenKind::OpenBracket),
            (offset, length, TokenKind::Ident),
        ] => text.get(*offset..*offset + *length) == Some("doc"),
        _ => false,
    }
}

fn violation_at(source: &SourceFile, offset: usize, message: &str) -> Violation {
    Violation::builder()
        .path(source.relative_path())
        .line(source.line_at(offset))
        .rule(RULE)
        .message(message)
        .build()
}
