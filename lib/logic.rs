//! What a prover answers, whatever its method: whether a formula is
//! satisfiable, and whether it is valid.
//!
//! Every prover of the series implements [`Prover`], so they can be run on
//! the same formulas and checked against each other, with the truth table as
//! ground truth.

use crate::semantics::Valuation;

// snippet: Prover
/// Whether a formula is satisfiable.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
// hide
#[must_use = "the answer of a prover"]
// end hide
pub enum SatStatus {
    /// Satisfiable: the formula is true under this valuation, a model.
    Sat(Valuation),
    /// No valuation makes the formula true.
    Unsat,
}

/// Whether a formula is valid.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
// hide
#[must_use = "the answer of a prover"]
// end hide
pub enum ProofStatus {
    /// Every valuation makes the formula true: it is a tautology.
    Proved,
    /// The formula is false under this valuation, a counterexample.
    Countered(Valuation),
}

/// A decision procedure for one formula, given when the prover is built.
///
/// Each answer comes with its evidence where there is some: a model of a
/// satisfiable formula, a counterexample to an invalid one.
pub trait Prover {
    /// Whether the formula is satisfiable.
    fn sat(&mut self) -> SatStatus;

    /// Whether the formula is valid.
    fn prove(&mut self) -> ProofStatus;
}
// end snippet
