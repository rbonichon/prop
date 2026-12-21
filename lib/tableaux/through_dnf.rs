use super::model;
use crate::logic::{ProofStatus, Prover, SatStatus};
use crate::normal_form::{complementary, Dnf, Nnf, TooLarge};
use crate::semantics::Valuation;
use crate::syntax::PropFormula;

// snippet: Tableaux through the DNF
/// The first tableau prover, the slow one: the DNF of part 3, built whole,
/// then searched.
///
/// The branches of the tableau are the conjunctions of the DNF, built by
/// distribution, and a branch closes when it holds a literal and its
/// opposite.  [`ThroughDnf::try_new`] builds every branch, for the formula and
/// for its negation; [`Prover::sat`] and [`Prover::prove`] then look for one
/// that stays open.  That is correct, and slow: every branch is built, even
/// when the first one settles the question or when a contradiction high in
/// the formula would close thousands at once.
///
/// [`Tableaux`](super::Tableaux) is the fix: it grows the same branches one at
/// a time and stops as soon as it knows.  The verdicts are the same, though the
/// evidence can differ: the open branch found here is the first set of the DNF
/// in its order, not the first open branch of the lazy search.
#[derive(Debug, Clone)]
pub struct ThroughDnf {
    /// The formula decided.
    formula: PropFormula,
    /// The branches of the tableau of the formula.
    branches: Dnf,
    /// The branches of the tableau of its negation.
    negation: Dnf,
}

impl ThroughDnf {
    /// Builds every branch of the tableaux of `formula` and of its negation.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when the NNF or the DNF of the formula or of its
    /// negation would be larger than [`Nnf::MAX_SIZE`].
    pub fn try_new(formula: PropFormula) -> Result<Self, TooLarge> {
        let branches = Dnf::by_distribution(&Nnf::try_from(&formula)?)?;
        let negation = Dnf::by_distribution(&Nnf::negation_of(&formula)?)?;
        Ok(Self {
            formula,
            branches,
            negation,
        })
    }

    /// The number of branches built, repeated ones merged as the DNF merges
    /// them: what the answers cost, whatever the questions.
    #[must_use]
    pub fn branches(&self) -> usize {
        self.branches
            .conjunctions()
            .len()
            .saturating_add(self.negation.conjunctions().len())
    }

    /// The valuation of the first branch of `dnf` without a literal and its
    /// opposite, or `None` when they all close.
    fn open(&self, dnf: &Dnf) -> Option<Valuation> {
        dnf.conjunctions()
            .iter()
            .find(|branch| !complementary(branch))
            .map(|open| {
                let literals = open.iter().map(|literal| (literal.name(), literal.sign()));
                model(&self.formula, literals)
            })
    }
}

impl TryFrom<PropFormula> for ThroughDnf {
    type Error = TooLarge;

    /// [`ThroughDnf::try_new`].
    fn try_from(formula: PropFormula) -> Result<Self, TooLarge> {
        Self::try_new(formula)
    }
}

impl Prover for ThroughDnf {
    fn sat(&mut self) -> SatStatus {
        self.open(&self.branches)
            .map_or(SatStatus::Unsat, SatStatus::Sat)
    }

    fn prove(&mut self) -> ProofStatus {
        self.open(&self.negation)
            .map_or(ProofStatus::Proved, ProofStatus::Countered)
    }
}
// end snippet
