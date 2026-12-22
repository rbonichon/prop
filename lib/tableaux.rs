//! Tableaux: proving a formula by refuting its negation.
//!
//! A tableau grows branches of signed formulas by the expansion rules: an
//! α-rule puts both its parts on the branch, a β-rule splits the branch in
//! two.  A branch closes when it holds a literal and its opposite; a branch
//! that stays open once fully expanded describes a model.  So a formula is
//! valid when the tableau of its negation closes every branch, and
//! satisfiable when its own tableau keeps one open.
//!
//! The branches of a fully expanded tableau are the conjunctions of the DNF
//! of part 3, and closing them is the first step of its simplification,
//! the one that drops complementary sets.  [`ThroughDnf`] decides that way,
//! and is slow: it builds every branch, for the formula and for its
//! negation, before it looks at any.  [`Tableaux`] gives the same verdicts
//! by growing the branches one at a time, depth first: it closes a branch as
//! soon as it holds a literal and its opposite, and stops at the first one
//! that stays open.

use crate::semantics::{Sign, Valuation};
use crate::syntax::PropFormula;

/// The tableau grown lazily, branch by branch.
mod lazy;
/// The tableau built whole as a DNF, then closed.
mod through_dnf;

pub use lazy::Tableaux;
pub use through_dnf::ThroughDnf;

/// The valuation an open branch with `literals`, signed atom names,
/// describes for `formula`: true for the positive ones, false for the
/// negative ones and for the atoms it does not mention, whose value does not
/// matter.
fn model<'name, I>(formula: &PropFormula, literals: I) -> Valuation
where
    I: IntoIterator<Item = (&'name str, Sign)>,
{
    let mut valuation: Valuation = formula
        .atoms()
        .into_iter()
        .map(|atom| (atom, false))
        .collect();
    valuation.extend(
        literals
            .into_iter()
            .map(|(name, sign)| (name.to_owned(), sign == Sign::Positive)),
    );
    valuation
}
