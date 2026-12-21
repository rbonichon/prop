//! A fixed set of propositions shared by the tests of the whole series.
//!
//! Every part of the series runs its code against the same inputs: classic
//! propositions of logic textbooks, in concrete syntax, each with its
//! status.
//!
//! The [`props`] template runs a test once per proposition, each case named
//! after it:
//!
//! ```ignore
//! #[apply(props)]
//! fn my_test(#[case] prop: Prop) { … }
//! ```

/// A generator of formulas.
mod formula;
/// The propositions and their template.
mod set;

pub(crate) use formula::formula;

pub(crate) use set::{
    props, Prop, Status, CONTRADICTION, CONTRAPOSITION, CONVERSE, DE_MORGAN, DISTRIBUTIVITY,
    DOUBLE_NEGATION, EXCLUDED_MIDDLE, EXCLUSIVE_OR, IMPLICATION, PEIRCE, SELF_NEGATION, SYLLOGISM,
};
