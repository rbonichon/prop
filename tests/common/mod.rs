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

/// The propositions and their template.
mod set;

pub(crate) use set::{
    props, CONTRADICTION, CONTRAPOSITION, CONVERSE, DE_MORGAN, DISTRIBUTIVITY, DOUBLE_NEGATION,
    EXCLUDED_MIDDLE, EXCLUSIVE_OR, IMPLICATION, PEIRCE, SELF_NEGATION, SYLLOGISM,
};
