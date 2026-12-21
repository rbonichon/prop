//! Errors of the syntax: what can go wrong going from text to a formula.

use core::error::Error;
use core::fmt;

use crate::syntax::{PropFormula, Var};

/// Error of parsing a [`PropFormula`] from
/// concrete syntax.
///
/// Every offset is a byte offset into the parsed string.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// A character that starts no token.
    UnexpectedChar {
        /// Where the character starts.
        offset: usize,
        /// The character.
        found: char,
    },
    /// A multi-character operator, starting at `offset`, cut short.
    IncompleteOperator {
        /// Where the operator starts.
        offset: usize,
        /// The whole operator its first character announced.
        operator: &'static str,
    },
    /// A token, written `found`, where the grammar allows none of its kind.
    UnexpectedToken {
        /// Where the token starts.
        offset: usize,
        /// The token, as written.
        found: String,
    },
    /// The input ends where the grammar needs more.
    UnexpectedEnd,
    /// The parenthesis opened at `offset` is never closed.
    UnclosedParen {
        /// Where the opening parenthesis is.
        offset: usize,
    },
    /// The formula, or its parentheses, nest deeper than
    /// [`PropFormula::MAX_HEIGHT`].
    TooDeep {
        /// Where the token one level too deep starts.
        offset: usize,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedChar { offset, found } => {
                write!(
                    f,
                    "unexpected character '{}' at offset {offset}",
                    found.escape_debug()
                )
            }
            Self::IncompleteOperator { offset, operator } => {
                write!(
                    f,
                    "incomplete operator at offset {offset}: expected `{operator}`"
                )
            }
            Self::UnexpectedToken { offset, found } => {
                write!(f, "unexpected `{found}` at offset {offset}")
            }
            Self::UnexpectedEnd => f.write_str("unexpected end of input"),
            Self::UnclosedParen { offset } => {
                write!(f, "parenthesis opened at offset {offset} is never closed")
            }
            Self::TooDeep { offset } => write!(f, "nesting too deep at offset {offset}"),
        }
    }
}

impl Error for ParseError {}

/// Error of [`PropFormula::try_atom`]:
/// the name is not an identifier of the concrete syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct InvalidName {
    /// The rejected name.
    pub name: Var,
}

impl fmt::Display for InvalidName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "\"{}\" is not a valid atom name",
            self.name.escape_debug()
        )
    }
}

impl Error for InvalidName {}

/// Error of the `try_` constructors of
/// [`PropFormula`]: the formula would be higher
/// than [`PropFormula::MAX_HEIGHT`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TooDeep;

impl fmt::Display for TooDeep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "formula higher than PropFormula::MAX_HEIGHT ({})",
            PropFormula::MAX_HEIGHT
        )
    }
}

impl Error for TooDeep {}
