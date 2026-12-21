//! Syntax of propositional logic: the abstract syntax tree, and the
//! transformations to and from its concrete, textual form.
//!
//! [`PropFormula`] goes to concrete syntax through its [`std::fmt::Display`]
//! implementation, and comes back through [`std::str::FromStr`].  The two are
//! inverse of each other on abstract syntax: `s.parse::<PropFormula>()?` is
//! `s.parse::<PropFormula>()?.to_string().parse()?`.

mod ast;
mod display;
pub mod lexer;
mod parser;

pub use ast::{PropFormula, Var};
