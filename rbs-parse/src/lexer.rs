//! Tokenizer for the Phase 1 RBS subset.
//!
//! Whitespace, comments, and newlines are dropped — they carry no
//! syntactic meaning in the subset we accept. Multi-line parameter
//! lists therefore "just work" (the parser never sees the embedded
//! newlines).

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Token {
    // Keywords
    Class,
    Module,
    Interface,
    End,
    Def,
    Self_,
    Bool,
    Nil,
    Void,
    Untyped,
    Include,

    // Punctuation
    Colon,
    Comma,
    Arrow,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Lt,
    Question,
    Dot,

    // Identifiers
    LIdent(String),
    UIdent(String),
}

#[derive(Debug, Clone)]
pub(crate) struct Spanned {
    pub token: Token,
    /// Byte offset of the first character of the token in the input.
    /// Phase 1 does not surface offsets in error messages; reserved
    /// for Phase 2 diagnostics.
    #[allow(dead_code)]
    pub offset: usize,
}

pub(crate) fn tokenize(src: &str) -> Result<Vec<Spanned>, String> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];

        // Whitespace (including newlines).
        if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
            i += 1;
            continue;
        }

        // Comments: `#` to end of line.
        if b == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        let start = i;

        // Multi-character punctuation.
        if b == b'-' && bytes.get(i + 1) == Some(&b'>') {
            out.push(Spanned {
                token: Token::Arrow,
                offset: start,
            });
            i += 2;
            continue;
        }

        // Single-character punctuation.
        let punct = match b {
            b':' => Some(Token::Colon),
            b',' => Some(Token::Comma),
            b'(' => Some(Token::LParen),
            b')' => Some(Token::RParen),
            b'[' => Some(Token::LBracket),
            b']' => Some(Token::RBracket),
            b'<' => Some(Token::Lt),
            b'?' => Some(Token::Question),
            b'.' => Some(Token::Dot),
            _ => None,
        };
        if let Some(t) = punct {
            out.push(Spanned {
                token: t,
                offset: start,
            });
            i += 1;
            continue;
        }

        // Identifier / keyword.
        if b.is_ascii_alphabetic() || b == b'_' {
            let mut j = i + 1;
            while j < bytes.len() {
                let c = bytes[j];
                if c.is_ascii_alphanumeric() || c == b'_' {
                    j += 1;
                } else {
                    break;
                }
            }
            let word = &src[i..j];
            let tok = match word {
                "class" => Token::Class,
                "module" => Token::Module,
                "interface" => Token::Interface,
                "end" => Token::End,
                "def" => Token::Def,
                "self" => Token::Self_,
                "bool" => Token::Bool,
                "nil" => Token::Nil,
                "void" => Token::Void,
                "untyped" => Token::Untyped,
                "include" => Token::Include,
                _ => {
                    if word.starts_with(|c: char| c.is_ascii_uppercase()) {
                        Token::UIdent(word.to_string())
                    } else {
                        Token::LIdent(word.to_string())
                    }
                }
            };
            out.push(Spanned {
                token: tok,
                offset: start,
            });
            i = j;
            continue;
        }

        return Err(format!(
            "unexpected character `{}` at offset {start}",
            char::from(b)
        ));
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Token> {
        tokenize(src)
            .unwrap()
            .into_iter()
            .map(|s| s.token)
            .collect()
    }

    #[test]
    fn empty_input_yields_no_tokens() {
        assert!(toks("").is_empty());
    }

    #[test]
    fn whitespace_and_newlines_are_dropped() {
        assert!(toks("   \n\t \r\n  ").is_empty());
    }

    #[test]
    fn comments_run_to_eol() {
        // The `class` keyword that follows the comment must still be
        // emitted — comments do not eat the newline they end on.
        assert_eq!(toks("# hi there\nclass"), vec![Token::Class]);
    }

    #[test]
    fn keywords_distinct_from_identifiers() {
        assert_eq!(
            toks("class foo Bar end"),
            vec![
                Token::Class,
                Token::LIdent("foo".to_string()),
                Token::UIdent("Bar".to_string()),
                Token::End
            ]
        );
    }

    #[test]
    fn arrow_is_two_chars() {
        assert_eq!(toks("->"), vec![Token::Arrow]);
    }

    #[test]
    fn dotted_self_method_name() {
        assert_eq!(
            toks("self.foo"),
            vec![
                Token::Self_,
                Token::Dot,
                Token::LIdent("foo".to_string())
            ]
        );
    }

    #[test]
    fn unexpected_character_errors() {
        let err = tokenize("class @").unwrap_err();
        assert!(err.contains('@'));
    }
}
