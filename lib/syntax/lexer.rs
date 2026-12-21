use std::iter::Peekable;
use std::str::CharIndices;

use anyhow::{bail, Result};

/// Words of the concrete syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// Name of a propositional variable.
    Ident(String),
    /// `~`
    Not,
    /// `/\`
    And,
    /// `\/`
    Or,
    /// `=>`
    Implies,
    /// `<=>`
    Iff,
    /// `(`
    LParen,
    /// `)`
    RParen,
}

/// Splits `input` into the tokens of the concrete syntax.
///
/// Whitespace separates tokens but is not required: operators are made of
/// characters an identifier can never contain, so `(P/\Q)` lexes as readily as
/// `( P /\ Q )`.
pub fn tokenize(input: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();

    while let Some((offset, c)) = chars.next() {
        let token = match c {
            _ if c.is_whitespace() => continue,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '~' => Token::Not,
            '/' => {
                expect(&mut chars, '\\', offset)?;
                Token::And
            }
            '\\' => {
                expect(&mut chars, '/', offset)?;
                Token::Or
            }
            '=' => {
                expect(&mut chars, '>', offset)?;
                Token::Implies
            }
            '<' => {
                expect(&mut chars, '=', offset)?;
                expect(&mut chars, '>', offset)?;
                Token::Iff
            }
            _ if is_ident_start(c) => Token::Ident(ident(c, &mut chars)),
            _ => bail!("unexpected character {c:?} at offset {offset}"),
        };
        tokens.push(token);
    }

    Ok(tokens)
}

/// Consumes the rest of an identifier started by `first`.
fn ident(first: char, chars: &mut Peekable<CharIndices<'_>>) -> String {
    let mut name = String::from(first);

    while let Some(&(_, c)) = chars.peek() {
        if !is_ident_continue(c) {
            break;
        }
        name.push(c);
        chars.next();
    }

    name
}

/// Consumes the continuation of a multi-character operator started at `offset`.
fn expect(chars: &mut Peekable<CharIndices<'_>>, expected: char, offset: usize) -> Result<()> {
    match chars.next() {
        Some((_, c)) if c == expected => Ok(()),
        Some((offset, c)) => bail!("expected {expected:?}, got {c:?} at offset {offset}"),
        None => bail!("expected {expected:?} at offset {offset}, got end of input"),
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::{tokenize, Token as T};

    #[test]
    fn operators_need_no_whitespace() {
        assert_eq!(
            tokenize("(P/\\Q)\\/~R").unwrap(),
            vec![
                T::LParen,
                T::Ident("P".to_string()),
                T::And,
                T::Ident("Q".to_string()),
                T::RParen,
                T::Or,
                T::Not,
                T::Ident("R".to_string()),
            ]
        );
    }

    #[test]
    fn arrows_are_longest_match() {
        assert_eq!(
            tokenize("p => q <=> r").unwrap(),
            vec![
                T::Ident("p".to_string()),
                T::Implies,
                T::Ident("q".to_string()),
                T::Iff,
                T::Ident("r".to_string()),
            ]
        );
    }

    #[test]
    fn long_identifier_is_one_token() {
        let name = format!("_{}", "aZ9_".repeat(64));
        assert_eq!(
            tokenize(&format!("{name}/\\{name}")).unwrap(),
            vec![T::Ident(name.clone()), T::And, T::Ident(name)]
        );
    }

    #[test]
    fn dangling_operator_is_an_error() {
        assert!(tokenize("p /").is_err());
        assert!(tokenize("p <= q").is_err());
        assert!(tokenize("p ! q").is_err());
    }
}
