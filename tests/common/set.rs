//! The propositions, and the template that runs a test on each.

use rstest_reuse::template;

// snippet: Proposition set
pub(crate) const EXCLUDED_MIDDLE: &str = r"p \/ ~p";
pub(crate) const DOUBLE_NEGATION: &str = "~~p <=> p";
pub(crate) const PEIRCE: &str = "((p => q) => p) => p";
pub(crate) const CONTRAPOSITION: &str = "(p => q) <=> (~q => ~p)";
pub(crate) const DE_MORGAN: &str = r"~(p /\ q) <=> ~p \/ ~q";
pub(crate) const DISTRIBUTIVITY: &str = r"p /\ (q \/ r) <=> p /\ q \/ p /\ r";
pub(crate) const SYLLOGISM: &str = r"(p => q) /\ (q => r) => p => r";
pub(crate) const IMPLICATION: &str = "p => q";
pub(crate) const CONVERSE: &str = "(p => q) => q => p";
pub(crate) const EXCLUSIVE_OR: &str = r"(p \/ q) /\ ~(p /\ q)";
pub(crate) const CONTRADICTION: &str = r"p /\ ~p";
pub(crate) const SELF_NEGATION: &str = "p <=> ~p";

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
pub(crate) fn props(#[case] prop: &str) {}
// end snippet
