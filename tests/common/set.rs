//! The propositions, and the template that runs a test on each.

use rstest_reuse::template;

// snippet: Proposition set
/// What the truth table of a proposition says about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    /// True under every valuation: a tautology.
    Valid,
    /// True under some valuations, false under others.
    Contingent,
    /// False under every valuation: a contradiction.
    Unsat,
}

/// A proposition in concrete syntax, and its status.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Prop {
    /// The proposition, in concrete syntax.
    text: &'static str,
    /// What its truth table says about it.
    status: Status,
}

impl Prop {
    /// The proposition, in concrete syntax.
    pub(crate) const fn text(self) -> &'static str {
        self.text
    }

    /// What its truth table says about it.
    pub(crate) const fn status(self) -> Status {
        self.status
    }

    /// A tautology.
    const fn valid(text: &'static str) -> Self {
        Self {
            text,
            status: Status::Valid,
        }
    }

    /// A proposition neither valid nor unsatisfiable.
    const fn contingent(text: &'static str) -> Self {
        Self {
            text,
            status: Status::Contingent,
        }
    }

    /// A contradiction.
    const fn unsat(text: &'static str) -> Self {
        Self {
            text,
            status: Status::Unsat,
        }
    }
}

pub(crate) const EXCLUDED_MIDDLE: Prop = Prop::valid(r"p \/ ~p");
pub(crate) const DOUBLE_NEGATION: Prop = Prop::valid("~~p <=> p");
pub(crate) const PEIRCE: Prop = Prop::valid("((p => q) => p) => p");
pub(crate) const CONTRAPOSITION: Prop = Prop::valid("(p => q) <=> (~q => ~p)");
pub(crate) const DE_MORGAN: Prop = Prop::valid(r"~(p /\ q) <=> ~p \/ ~q");
pub(crate) const DISTRIBUTIVITY: Prop = Prop::valid(r"p /\ (q \/ r) <=> p /\ q \/ p /\ r");
pub(crate) const SYLLOGISM: Prop = Prop::valid(r"(p => q) /\ (q => r) => p => r");
pub(crate) const IMPLICATION: Prop = Prop::contingent("p => q");
pub(crate) const CONVERSE: Prop = Prop::contingent("(p => q) => q => p");
pub(crate) const EXCLUSIVE_OR: Prop = Prop::contingent(r"(p \/ q) /\ ~(p /\ q)");
pub(crate) const CONTRADICTION: Prop = Prop::unsat(r"p /\ ~p");
pub(crate) const SELF_NEGATION: Prop = Prop::unsat("p <=> ~p");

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
pub(crate) fn props(#[case] prop: Prop) {}
// end snippet
