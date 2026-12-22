//! Simple solvers for propositional logic.
//!
//! [`syntax`] defines formulas, and reads and prints them in a concrete
//! syntax where `~`, `/\`, `\/`, `=>` and `<=>` are negation, conjunction,
//! disjunction, implication and equivalence:
//!
//! ```
//! use prop::syntax::PropFormula;
//!
//! let formula: PropFormula = r"(p /\ q) => r".parse()?;
//! assert_eq!(formula.to_string(), r"p /\ q => r");
//! # Ok::<(), prop::syntax::ParseError>(())
//! ```
//!
//! [`semantics`] gives them a meaning: a [`Valuation`](semantics::Valuation)
//! assigns truth values to atoms, [`PropFormula::eval`](syntax::PropFormula::eval)
//! evaluates a formula under one, and [`valuations`](semantics::valuations)
//! enumerates every valuation of a set of atoms.
//!
//! [`normal_form`] rewrites formulas into negation, disjunctive and
//! conjunctive normal forms, over the signed atoms of
//! [`semantics::Signed`].
//!
//! [`logic`] states the questions every prover answers, as the
//! [`Prover`](logic::Prover) trait: is a formula satisfiable, is it valid,
//! each answer with its evidence.  The provers:
//!
//! - [`truth_table`]: reads the truth table, row by row.
//! - [`tableaux`]: builds the branches of the tableau of the formula or of
//!   its negation as a DNF and searches them, and, the fast way, grows them
//!   one at a time until one stays open.

extern crate alloc;

pub mod logic;
pub mod normal_form;
pub mod semantics;
pub mod syntax;
pub mod tableaux;
pub mod truth_table;
