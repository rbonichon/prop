//! Semantics of propositional logic: what makes a formula true.
//!
//! A [`Valuation`] gives a truth value to atoms, and [`PropFormula::eval`]
//! gives the truth value of a formula under one.  Every procedure of the
//! series answers a question about valuations: whether one makes a formula
//! true (satisfiability), or whether all of them do (validity).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::rc::Rc;
use core::iter::FusedIterator;
use core::ops::Not;

use crate::syntax::{PropFormula, Shared, Var};

/// A row of bits that counts in binary, for the odometer.
mod bits;

use bits::Bits;

// snippet: Valuation
/// Truth values of atoms, by name: an interpretation of the atoms of a
/// formula, under which [`PropFormula::eval`] gives it a truth value.
pub type Valuation = BTreeMap<Var, bool>;
// end snippet

// snippet: Signs
/// Whether something is asserted true or asserted false.
// hide
#[expect(
    clippy::exhaustive_enums,
    reason = "a sign is positive or negative, and nothing else"
)]
// end hide
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sign {
    /// Asserted false.  Ordered first, so that `~p` sorts before `p`.
    Negative,
    /// Asserted true.
    Positive,
}

/// A value with a sign: on an atom's name, a literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Signed<T> {
    /// The value signed.  Compared before the sign, so that in a sorted set
    /// a value's two signs are neighbours.
    value: T,
    /// Its sign.
    sign: Sign,
}
// end snippet

impl Not for Sign {
    type Output = Self;

    /// The opposite sign.
    fn not(self) -> Self {
        match self {
            Self::Positive => Self::Negative,
            Self::Negative => Self::Positive,
        }
    }
}

impl From<bool> for Sign {
    /// [`Sign::Positive`] for true, [`Sign::Negative`] for false.
    fn from(value: bool) -> Self {
        if value {
            Self::Positive
        } else {
            Self::Negative
        }
    }
}

impl<T> Signed<T> {
    /// `value` with `sign`.
    pub(crate) const fn new(sign: Sign, value: T) -> Self {
        Self { value, sign }
    }

    /// The value signed.
    #[must_use]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Its sign.
    #[must_use]
    pub const fn sign(&self) -> Sign {
        self.sign
    }

    /// Whether the value is asserted true.
    #[must_use]
    pub const fn is_positive(&self) -> bool {
        matches!(self.sign, Sign::Positive)
    }

    /// The same value with the opposite sign: `~p` for `p`, `p` for `~p`.
    #[must_use]
    pub fn opposite(&self) -> Self
    where
        T: Clone,
    {
        Self::new(!self.sign, self.value.clone())
    }
}

/// `value` asserted true.
pub(crate) const fn positive<T>(value: T) -> Signed<T> {
    Signed::new(Sign::Positive, value)
}

/// `value` asserted false.
pub(crate) const fn negative<T>(value: T) -> Signed<T> {
    Signed::new(Sign::Negative, value)
}

#[expect(
    clippy::multiple_inherent_impl,
    reason = "the semantics of formulas live here, their syntax in syntax::ast"
)]
impl PropFormula {
    // snippet: Atoms
    /// The names of the atoms of the formula, each once, in sorted order, so
    /// that anything enumerated from them comes in the same order every time.
    ///
    /// A shared subformula is visited once, so the time is linear in the
    /// number of distinct nodes.
    #[must_use]
    pub fn atoms(&self) -> BTreeSet<Var> {
        let mut atoms = BTreeSet::new();
        collect_atoms(self, &mut atoms, &mut Shared::new());
        atoms
    }
    // end snippet

    // snippet: Evaluation
    /// The truth value of the formula under `valuation`.
    ///
    /// `None` when the evaluation needs an atom `valuation` has no value for.
    /// `/\`, `\/` and `=>` stop at their left operand when it decides, as
    /// `&&` and `||` do, so `p /\ q` is false under `p = false` alone.
    // hide
    ///
    /// It visits a shared node once per path to it: on a formula that reuses
    /// subformulas it takes time linear in the formula's size as a tree, not
    /// in its number of nodes.
    // end hide
    #[must_use]
    pub fn eval(&self, valuation: &Valuation) -> Option<bool> {
        Some(match self {
            Self::Atom { name } => *valuation.get(name)?,
            Self::Not { formula } => !formula.eval(valuation)?,
            Self::And { lhs, rhs } => lhs.eval(valuation)? && rhs.eval(valuation)?,
            Self::Or { lhs, rhs } => lhs.eval(valuation)? || rhs.eval(valuation)?,
            Self::Implies { lhs, rhs } => !lhs.eval(valuation)? || rhs.eval(valuation)?,
            Self::Iff { lhs, rhs } => lhs.eval(valuation)? == rhs.eval(valuation)?,
        })
    }
    // end snippet
}

/// Adds the atoms of `formula` to `atoms`, skipping the shared subformulas
/// `shared` has visited already.
fn collect_atoms(formula: &PropFormula, atoms: &mut BTreeSet<Var>, shared: &mut Shared<()>) {
    let mut operand = |part: &Rc<PropFormula>, memo: &mut Shared<()>| {
        memo.visit(part, |node, inner| collect_atoms(node, atoms, inner));
    };
    match formula {
        PropFormula::Atom { name } => {
            let _new = atoms.insert(name.clone());
        }
        PropFormula::Not { formula: negated } => operand(negated, shared),
        PropFormula::And { lhs, rhs }
        | PropFormula::Or { lhs, rhs }
        | PropFormula::Implies { lhs, rhs }
        | PropFormula::Iff { lhs, rhs } => {
            operand(lhs, shared);
            operand(rhs, shared);
        }
    }
}

// snippet: Valuations
/// The valuations of `atoms`, one per row of their truth table, produced
/// lazily.
///
/// The first atom is the most significant: the rows of `p` and `q` are 00,
/// 01, 10 and 11.  No atoms make one row, the empty valuation.
#[must_use]
pub fn valuations(atoms: &BTreeSet<Var>) -> Valuations {
    Valuations {
        atoms: atoms.iter().cloned().collect(),
        next: Some(Bits::zeros(atoms.len())),
    }
}

/// The valuations of a set of atoms, from [`valuations`]: the rows of their
/// truth table.
///
/// The current row is a vector of bits, packed in words and incremented like
/// an odometer, so there is no bound on the number of atoms: a search can stop at the first
/// row it needs long before the `2^n` rows of `n` atoms run out.
#[derive(Debug, Clone)]
pub struct Valuations {
    /// The atoms, in column order.
    atoms: Vec<Var>,
    /// The bits of the next row, `None` once the last row is out.
    next: Option<Bits>,
}

impl Iterator for Valuations {
    type Item = Valuation;

    fn next(&mut self) -> Option<Valuation> {
        let mut row = self.next.take()?;
        let valuation = self.atoms.iter().cloned().zip(row.iter()).collect();
        // Wrapping back to all zeros means that was the last row.
        if !row.increment() {
            self.next = Some(row);
        }
        Some(valuation)
    }
}

impl FusedIterator for Valuations {}
// end snippet

/// Whether `formula` is true under `valuation`, a row of its truth table.
///
/// A valuation missing an atom the evaluation needs gives no value, and the
/// formula does not hold there.
pub(crate) fn holds(formula: &PropFormula, valuation: &Valuation) -> bool {
    formula.eval(valuation) == Some(true)
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeSet;

    use super::{valuations, Valuation};
    use crate::syntax::PropFormula as F;

    // snippet: Valuations by counter
    /// The rows of the truth table of `atoms` by counting from 0 to `2^n`:
    /// row number `row` gives each atom a bit of `row`, the first atom the
    /// most significant.  The obvious version, bounded by the width of `u64`.
    // hide
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "count < 64 and index < count: no shift or subtraction overflows"
    )]
    // end hide
    fn valuations_by_counter(atoms: &BTreeSet<String>) -> impl Iterator<Item = Valuation> + '_ {
        let count = atoms.len();
        assert!(count < 64, "{count} atoms: 2^{count} rows");
        (0..1 << count).map(move |row: u64| {
            atoms
                .iter()
                .enumerate()
                .map(|(index, atom)| (atom.clone(), (row >> (count - 1 - index)) & 1 == 1))
                .collect()
        })
    }
    // end snippet

    /// The atoms `p00`, `p01`, ... up to `count` of them: zero-padded, so that
    /// their sorted order is their numeric order.
    fn numbered(count: usize) -> BTreeSet<String> {
        (0..count).map(|index| format!("p{index:02}")).collect()
    }

    #[test]
    fn rows_count_in_binary_first_atom_most_significant() {
        let atoms = BTreeSet::from(["p".to_owned(), "q".to_owned()]);
        let rows: Vec<Vec<bool>> = valuations(&atoms)
            .map(|valuation| valuation.into_values().collect())
            .collect();
        assert_eq!(
            rows,
            [[false, false], [false, true], [true, false], [true, true]]
        );
    }

    #[test]
    fn the_rows_stay_exhausted() {
        let mut rows = valuations(&BTreeSet::from(["p".to_owned()]));
        assert_eq!(rows.by_ref().count(), 2);
        assert_eq!(rows.next(), None);
        assert_eq!(rows.next(), None);
    }

    #[test]
    fn no_atoms_make_one_empty_row() {
        assert_eq!(
            valuations(&BTreeSet::new()).collect::<Vec<_>>(),
            [Valuation::new()]
        );
    }

    #[test]
    fn the_odometer_counts_like_the_counter() {
        for count in 0..=6 {
            let atoms = numbered(count);
            assert!(
                valuations(&atoms).eq(valuations_by_counter(&atoms)),
                "{count}"
            );
        }
    }

    /// The valuation giving `p` and `q` the values `p` and `q`.
    fn pq(p: bool, q: bool) -> Valuation {
        Valuation::from([("p".to_owned(), p), ("q".to_owned(), q)])
    }

    #[test]
    fn a_shared_subformula_is_visited_once() {
        // 64 doublings: 2^64 paths to p.
        let doubled = (0..64).fold(F::atom("p"), |half, _: usize| F::and(half.clone(), half));
        assert_eq!(doubled.atoms(), ["p".to_owned()].into());
    }

    #[test]
    fn atoms_are_listed_once_in_sorted_order() {
        let formula: F = r"(r => q) /\ ~(p <=> r) \/ q".parse().unwrap();
        assert_eq!(
            formula.atoms().into_iter().collect::<Vec<_>>(),
            ["p", "q", "r"]
        );
        assert_eq!(F::atom("p").atoms().len(), 1);
    }

    #[test]
    fn each_connective_has_its_truth_table() {
        let [p, q] = ["p", "q"].map(F::atom);
        let connectives = [
            (F::not(p.clone()), [true, true, false, false]),
            (F::and(p.clone(), q.clone()), [false, false, false, true]),
            (F::or(p.clone(), q.clone()), [false, true, true, true]),
            (F::implies(p.clone(), q.clone()), [true, true, false, true]),
            (F::iff(p, q), [true, false, false, true]),
        ];
        let rows = [(false, false), (false, true), (true, false), (true, true)];
        for (formula, column) in connectives {
            for ((p_value, q_value), expected) in rows.into_iter().zip(column) {
                let valuation = pq(p_value, q_value);
                assert_eq!(formula.eval(&valuation), Some(expected), "{formula}");
            }
        }
    }

    #[test]
    fn an_atom_without_a_value_has_no_truth_value() {
        let formula: F = r"p /\ q".parse().unwrap();
        let only_p = |p| Valuation::from([("p".to_owned(), p)]);
        assert_eq!(formula.eval(&only_p(true)), None);
        // The left operand decides: `q` is never looked at.
        assert_eq!(formula.eval(&only_p(false)), Some(false));
    }
}
