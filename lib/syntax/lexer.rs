//! Lexing: from a string to the tokens of the concrete syntax.

// snippet: lib/syntax/lexer.rs
use core::fmt;
use core::iter::Peekable;
use core::str::CharIndices;

use crate::syntax::ParseError;

/// Words of the concrete syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Token {
    /// Name of a propositional variable.
    Ident(String),
    /// Negation, `~`.
    Not,
    /// Conjunction, `/\`.
    And,
    /// Disjunction, `\/`.
    Or,
    /// Implication, `=>`.
    Implies,
    /// Equivalence, `<=>`.
    Iff,
    /// Opening parenthesis, `(`.
    LParen,
    /// Closing parenthesis, `)`.
    RParen,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ident(name) => name,
            Self::Not => "~",
            Self::And => "/\\",
            Self::Or => "\\/",
            Self::Implies => "=>",
            Self::Iff => "<=>",
            Self::LParen => "(",
            Self::RParen => ")",
        })
    }
}

/// A token and the byte offset it starts at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Spanned {
    /// Byte offset of the token's first character.
    pub offset: usize,
    /// The token.
    pub token: Token,
}

/// Splits `input` into the tokens of the concrete syntax.
///
/// Whitespace separates tokens but is not required: operators are made of
/// characters an identifier can never contain, so `(p/\q)` lexes as readily as
/// `( p /\ q )`.
pub(super) fn tokenize(input: &str) -> Result<Vec<Spanned>, ParseError> {
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();

    while let Some((offset, ch)) = chars.next() {
        let token = match ch {
            _ if ch.is_whitespace() => continue,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '~' => Token::Not,
            '/' => {
                expect(&mut chars, "/\\", offset)?;
                Token::And
            }
            '\\' => {
                expect(&mut chars, "\\/", offset)?;
                Token::Or
            }
            '=' => {
                expect(&mut chars, "=>", offset)?;
                Token::Implies
            }
            '<' => {
                expect(&mut chars, "<=>", offset)?;
                Token::Iff
            }
            _ if is_ident_start(ch) => Token::Ident(ident(ch, &mut chars)),
            found => return Err(ParseError::UnexpectedChar { offset, found }),
        };
        tokens.push(Spanned { offset, token });
    }

    Ok(tokens)
}

/// Reports whether `name` is an identifier of the concrete syntax, so that an
/// atom of that name prints as something the lexer reads back as one token.
pub(super) fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(is_ident_start) && chars.all(is_ident_continue)
}

/// Consumes the rest of an identifier started by `first`.
fn ident(first: char, chars: &mut Peekable<CharIndices<'_>>) -> String {
    let mut name = String::from(first);
    while let Some((_, ch)) = chars.next_if(|&(_, next)| is_ident_continue(next)) {
        name.push(ch);
    }
    name
}

/// Consumes the rest of `operator`, whose first character started at `offset`.
fn expect(
    chars: &mut Peekable<CharIndices<'_>>,
    operator: &'static str,
    offset: usize,
) -> Result<(), ParseError> {
    for expected in operator.chars().skip(1) {
        if chars.next_if(|&(_, ch)| ch == expected).is_none() {
            return Err(ParseError::IncompleteOperator { offset, operator });
        }
    }
    Ok(())
}

/// Reports whether `ch` can start an identifier.
fn is_ident_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

/// Reports whether `ch` can continue an identifier.
fn is_ident_continue(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

// end snippet

#[cfg(test)]
mod tests {
    use super::{is_identifier, tokenize, Token as T};
    use crate::syntax::ParseError;

    fn tokens(input: &str) -> Vec<T> {
        tokenize(input)
            .expect("lexing failure")
            .into_iter()
            .map(|spanned| spanned.token)
            .collect()
    }

    #[test]
    fn operators_need_no_whitespace() {
        assert_eq!(
            tokens("(p/\\q)\\/~r"),
            vec![
                T::LParen,
                T::Ident("p".to_owned()),
                T::And,
                T::Ident("q".to_owned()),
                T::RParen,
                T::Or,
                T::Not,
                T::Ident("r".to_owned()),
            ]
        );
    }

    #[test]
    fn arrows_are_longest_match() {
        assert_eq!(
            tokens("p => q <=> r"),
            vec![
                T::Ident("p".to_owned()),
                T::Implies,
                T::Ident("q".to_owned()),
                T::Iff,
                T::Ident("r".to_owned()),
            ]
        );
    }

    #[test]
    fn long_identifier_is_one_token() {
        let name = format!("_{}", "aZ9_".repeat(64));
        assert_eq!(
            tokens(&format!("{name}/\\{name}")),
            vec![T::Ident(name.clone()), T::And, T::Ident(name)]
        );
    }

    #[test]
    fn tokens_carry_their_byte_offset() {
        let offsets: Vec<usize> = tokenize("\u{e9} /\\ q")
            .unwrap()
            .iter()
            .map(|spanned| spanned.offset)
            .collect();
        assert_eq!(offsets, vec![0, 3, 6]);
    }

    #[test]
    fn errors_locate_the_offending_input() {
        assert_eq!(
            tokenize("p /"),
            Err(ParseError::IncompleteOperator {
                offset: 2,
                operator: "/\\"
            })
        );
        assert_eq!(
            tokenize("p <= q"),
            Err(ParseError::IncompleteOperator {
                offset: 2,
                operator: "<=>"
            })
        );
        assert_eq!(
            tokenize("p ! q"),
            Err(ParseError::UnexpectedChar {
                offset: 2,
                found: '!'
            })
        );
    }

    #[test]
    fn identifiers_are_what_the_lexer_reads_as_one() {
        for name in ["p", "_", "_g0", "aZ9_", "\u{e9}t\u{e9}"] {
            assert!(is_identifier(name), "{name:?}");
        }
        for name in ["", "0p", "a b", "a\\/b", "p~"] {
            assert!(!is_identifier(name), "{name:?}");
        }
    }
}
