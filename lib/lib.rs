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

extern crate alloc;

pub mod syntax;
