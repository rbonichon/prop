//! A fixed set of propositions shared by the tests of the whole series.
//!
//! Every part of the series runs its code against the same inputs: here, the
//! parser and the printer; later on, the decision procedures.  They are
//! classic propositions of logic textbooks, in concrete syntax.
//!
//! The [`props`] template runs a test once per proposition, each case named
//! after it:
//!
//! ```ignore
//! #[apply(props)]
//! fn my_test(#[case] prop: &str) { … }
//! ```

// Each test binary uses its own subset of this module, and cargo also builds
// this file alone as a test binary, where the template is never applied.
#![allow(dead_code, unused_macros)]

use rstest_reuse::template;

// snippet: Proposition set
pub const EXCLUDED_MIDDLE: &str = r"P \/ ~P";
pub const DOUBLE_NEGATION: &str = r"~~P <=> P";
pub const PEIRCE: &str = r"((P => Q) => P) => P";
pub const CONTRAPOSITION: &str = r"(P => Q) <=> (~Q => ~P)";
pub const DE_MORGAN: &str = r"~(P /\ Q) <=> ~P \/ ~Q";
pub const DISTRIBUTIVITY: &str = r"P /\ (Q \/ R) <=> P /\ Q \/ P /\ R";
pub const SYLLOGISM: &str = r"(P => Q) /\ (Q => R) => P => R";
pub const IMPLICATION: &str = r"P => Q";
pub const CONVERSE: &str = r"(P => Q) => Q => P";
pub const EXCLUSIVE_OR: &str = r"(P \/ Q) /\ ~(P /\ Q)";
pub const CONTRADICTION: &str = r"P /\ ~P";
pub const SELF_NEGATION: &str = r"P <=> ~P";

/// Runs a test once per proposition of the set.
///
/// The template is pasted where it is applied, so its cases name the
/// propositions by their full path: a test file uses it after `mod common;`.
#[template]
#[rstest]
#[case::excluded_middle(crate::common::EXCLUDED_MIDDLE)]
#[case::double_negation(crate::common::DOUBLE_NEGATION)]
#[case::peirce(crate::common::PEIRCE)]
#[case::contraposition(crate::common::CONTRAPOSITION)]
#[case::de_morgan(crate::common::DE_MORGAN)]
#[case::distributivity(crate::common::DISTRIBUTIVITY)]
#[case::syllogism(crate::common::SYLLOGISM)]
#[case::implication(crate::common::IMPLICATION)]
#[case::converse(crate::common::CONVERSE)]
#[case::exclusive_or(crate::common::EXCLUSIVE_OR)]
#[case::contradiction(crate::common::CONTRADICTION)]
#[case::self_negation(crate::common::SELF_NEGATION)]
pub fn props(#[case] prop: &str) {}
// end snippet
