use std::mem::take;

use bon::Builder;

use crate::ExecuteError;

#[derive(Debug, Default)]
pub(crate) struct Token {
    pub(crate) text: String,
    pub(crate) quoted: bool,
}

#[derive(Builder)]
struct Tokenizer {
    #[builder(default)]
    tokens: Vec<Token>,
    #[builder(default)]
    current: Token,
    #[builder(default)]
    started: bool,
    #[builder(default)]
    in_quote: bool,
    #[builder(default)]
    escaped: bool,
}

impl Tokenizer {
    fn feed(&mut self, character: char) {
        if self.in_quote {
            self.feed_quoted(character);
        } else if character == '"' {
            self.in_quote = true;
            self.started = true;
            self.current.quoted = true;
        } else if character.is_whitespace() {
            self.finish_token();
        } else {
            self.current.text.push(character);
            self.started = true;
        }
    }

    fn feed_quoted(&mut self, character: char) {
        let reserved = matches!(character, '"' | '`' | '$' | '\\');
        if self.escaped {
            if !reserved {
                self.current.text.push('\\');
            }
            self.current.text.push(character);
            self.escaped = false;
        } else {
            match character {
                '\\' => self.escaped = true,
                '"' => self.in_quote = false,
                other => self.current.text.push(other),
            }
        }
    }

    fn finish_token(&mut self) {
        if self.started {
            self.tokens.push(take(&mut self.current));
            self.started = false;
        }
    }
}

pub(crate) fn tokenize(text: &str) -> Result<Vec<Token>, ExecuteError> {
    let mut tokenizer = Tokenizer::builder().build();
    text.chars().for_each(|character| tokenizer.feed(character));
    if tokenizer.in_quote {
        return Err(ExecuteError::UnterminatedQuote);
    }
    tokenizer.finish_token();
    Ok(tokenizer.tokens)
}
