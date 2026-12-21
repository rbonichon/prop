//! Syntax of propositional logic: the abstract syntax tree, and the
//! transformations to and from its concrete, textual form.
//!
//! [`PropFormula`] goes to concrete syntax through its [`std::fmt::Display`]
//! implementation, and comes back through [`std::str::FromStr`].  The two are
//! inverse of each other on abstract syntax: `s.parse::<PropFormula>()?` is
//! `s.parse::<PropFormula>()?.to_string().parse()?`.  This holds for every
//! formula, since the constructors only accept atom names that are
//! identifiers of the concrete syntax.

/// The abstract syntax tree and its constructors.
mod ast;
/// Printing a formula in concrete syntax.
mod display;
/// What can go wrong reading a formula.
mod error;
/// Splitting concrete syntax into tokens.
mod lexer;
/// Building a formula from tokens.
mod parser;
/// Walks over formulas whose subformulas are shared.
mod shared;

pub use ast::{PropFormula, Var};
pub use error::{InvalidName, ParseError, TooDeep};
pub(crate) use shared::Shared;
