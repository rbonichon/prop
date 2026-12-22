//! Disjunctive and conjunctive normal forms, as sets of sets of literals.
//!
//! A [`Dnf`] is a disjunction of conjunctions of literals, a [`Cnf`] a
//! conjunction of disjunctions (clauses).  Both are sets, as in Harrison's
//! Handbook: duplicates vanish, and the order is the same every time.

use alloc::collections::BTreeSet;
use alloc::rc::Rc;
use core::fmt;

use crate::normal_form::{Literal, Nnf, TooLarge};
use crate::semantics::{holds, valuations, Sign, Signed, Valuation};
use crate::syntax::PropFormula;

/// A set of literals: a conjunction in a [`Dnf`], a clause in a [`Cnf`].
type Literals = BTreeSet<Literal>;

/// How the empty disjunction prints: `⊥`, false.
const FALSE: &str = "\u{22a5}";

/// How the empty conjunction prints: `⊤`, true.
const TRUE: &str = "\u{22a4}";

/// A formula in disjunctive normal form: a disjunction of conjunctions of
/// literals.
///
/// No conjunction is empty.  The empty disjunction is false.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Dnf {
    /// The conjunctions.
    conjunctions: BTreeSet<Literals>,
}

/// A formula in conjunctive normal form: a conjunction of clauses, each a
/// disjunction of literals.
///
/// No clause is empty.  The empty conjunction is true.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Cnf {
    /// The clauses.
    clauses: BTreeSet<Literals>,
}

impl Dnf {
    // snippet: DNF from the truth table
    /// The DNF read off the truth table of `formula`: one conjunction per
    /// row where it is true, giving every atom the value of that row.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when the truth table, read row by row, would
    /// hold more than [`Nnf::MAX_SIZE`] cells.
    // hide
    ///
    /// The bound is on cells, not on time: each row evaluates `formula` with
    /// [`PropFormula::eval`], which visits a shared node once per path to it,
    /// so a formula with much sharing takes time exponential in its number
    /// of nodes on every row.
    // end hide
    pub fn from_truth_table(formula: &PropFormula) -> Result<Self, TooLarge> {
        let atoms = formula.atoms();
        if !fits(atoms.len()) {
            return Err(TooLarge);
        }
        let conjunctions = valuations(&atoms)
            .filter(|row| holds(formula, row))
            .map(|row| {
                row.into_iter()
                    .map(|(name, value)| Signed::new(Sign::from(value), Rc::from(name)))
                    .collect()
            })
            .collect();
        Ok(Self { conjunctions })
    }
    // end snippet

    /// The DNF of `nnf` by distributing `/\` over `\/`, unsimplified.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when the result could hold more than
    /// [`Nnf::MAX_SIZE`] literals, which is checked before building it.
    pub fn by_distribution(nnf: &Nnf) -> Result<Self, TooLarge> {
        within_bound(nnf, Product::And)?;
        Ok(Self {
            conjunctions: distribute(nnf, Product::And),
        })
    }

    /// Drops the conjunctions holding a literal and its opposite, which are
    /// false under every valuation, then those that contain another
    /// conjunction, which are true only where it is: `p \/ p /\ q` is `p`.
    #[must_use]
    pub fn simplified(self) -> Self {
        Self {
            conjunctions: minimal(consistent(self.conjunctions)),
        }
    }

    /// The conjunctions.
    #[must_use]
    pub const fn conjunctions(&self) -> &BTreeSet<BTreeSet<Literal>> {
        &self.conjunctions
    }

    /// The truth value under `valuation`, `None` when an atom of the form
    /// has no value there, even one the result does not depend on.
    #[must_use]
    pub fn eval(&self, valuation: &Valuation) -> Option<bool> {
        self.conjunctions
            .iter()
            .try_fold(false, |any, conjunction| {
                Some(any | all(conjunction, valuation)?)
            })
    }
}

impl TryFrom<&PropFormula> for Dnf {
    type Error = TooLarge;

    /// The simplified DNF of `formula`, by distribution over its NNF.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when the NNF or the DNF would be larger than
    /// [`Nnf::MAX_SIZE`].
    fn try_from(formula: &PropFormula) -> Result<Self, TooLarge> {
        Ok(Self::by_distribution(&Nnf::try_from(formula)?)?.simplified())
    }
}

impl Cnf {
    /// The CNF of `nnf` by distributing `\/` over `/\`, unsimplified.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when the result could hold more than
    /// [`Nnf::MAX_SIZE`] literals, which is checked before building it.
    pub fn by_distribution(nnf: &Nnf) -> Result<Self, TooLarge> {
        within_bound(nnf, Product::Or)?;
        Ok(Self {
            clauses: distribute(nnf, Product::Or),
        })
    }

    /// Drops the clauses holding a literal and its opposite, which are true
    /// under every valuation, then those that contain another clause, which
    /// are false only where it is: `p /\ (p \/ q)` is `p`.
    #[must_use]
    pub fn simplified(self) -> Self {
        Self {
            clauses: minimal(consistent(self.clauses)),
        }
    }

    /// The clauses.
    #[must_use]
    pub const fn clauses(&self) -> &BTreeSet<BTreeSet<Literal>> {
        &self.clauses
    }

    /// The truth value under `valuation`, `None` when an atom of the form
    /// has no value there, even one the result does not depend on.
    #[must_use]
    pub fn eval(&self, valuation: &Valuation) -> Option<bool> {
        self.clauses.iter().try_fold(true, |every, clause| {
            Some(every & !all_false(clause, valuation)?)
        })
    }
}

impl TryFrom<&PropFormula> for Cnf {
    type Error = TooLarge;

    /// The simplified CNF of `formula`, by distribution over its NNF.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when the NNF or the CNF would be larger than
    /// [`Nnf::MAX_SIZE`].
    fn try_from(formula: &PropFormula) -> Result<Self, TooLarge> {
        Ok(Self::by_distribution(&Nnf::try_from(formula)?)?.simplified())
    }
}

/// The connective of an [`Nnf`] whose operands' sets multiply when
/// distributing; the other one unites them.
#[derive(Debug, Clone, Copy)]
enum Product {
    /// `/\` multiplies: a DNF.
    And,
    /// `\/` multiplies: a CNF.
    Or,
}

// snippet: Distribution
/// The sets of literals of `nnf` in normal form: `product` multiplies the
/// sets of its operands, pairing each set on the left with each on the
/// right; the other connective unites them.
fn distribute(nnf: &Nnf, product: Product) -> BTreeSet<Literals> {
    match (nnf, product) {
        (Nnf::Literal(literal), _) => BTreeSet::from([BTreeSet::from([literal.clone()])]),
        (Nnf::And(lhs, rhs), Product::And) | (Nnf::Or(lhs, rhs), Product::Or) => {
            let right = distribute(rhs, product);
            distribute(lhs, product)
                .iter()
                .flat_map(|left| right.iter().map(|set| left.union(set).cloned().collect()))
                .collect()
        }
        (Nnf::And(lhs, rhs), Product::Or) | (Nnf::Or(lhs, rhs), Product::And) => {
            let mut sets = distribute(lhs, product);
            sets.extend(distribute(rhs, product));
            sets
        }
    }
}
// end snippet

/// Whether the truth table over `atoms` atoms, `2^atoms` rows of `atoms`
/// cells, holds at most [`Nnf::MAX_SIZE`] cells.
fn fits(atoms: usize) -> bool {
    u32::try_from(atoms)
        .ok()
        .and_then(|exponent| usize::checked_shl(1, exponent))
        .and_then(|rows| rows.checked_mul(atoms))
        .is_some_and(|cells| cells <= Nnf::MAX_SIZE)
}

/// Checks that [`distribute`] of `nnf` holds at most [`Nnf::MAX_SIZE`]
/// literals, by an upper bound computed in time linear in `nnf`.
fn within_bound(nnf: &Nnf, product: Product) -> Result<(), TooLarge> {
    /// Upper bounds on the number of sets and of literals, `None` past
    /// `usize::MAX`.
    fn bound(nnf: &Nnf, product: Product) -> Option<(usize, usize)> {
        match (nnf, product) {
            (Nnf::Literal(_), _) => Some((1, 1)),
            (Nnf::And(lhs, rhs), Product::And) | (Nnf::Or(lhs, rhs), Product::Or) => {
                let ((lhs_sets, lhs_literals), (rhs_sets, rhs_literals)) =
                    (bound(lhs, product)?, bound(rhs, product)?);
                let literals = lhs_literals
                    .checked_mul(rhs_sets)?
                    .checked_add(rhs_literals.checked_mul(lhs_sets)?)?;
                Some((lhs_sets.checked_mul(rhs_sets)?, literals))
            }
            (Nnf::And(lhs, rhs), Product::Or) | (Nnf::Or(lhs, rhs), Product::And) => {
                let ((lhs_sets, lhs_literals), (rhs_sets, rhs_literals)) =
                    (bound(lhs, product)?, bound(rhs, product)?);
                Some((
                    lhs_sets.checked_add(rhs_sets)?,
                    lhs_literals.checked_add(rhs_literals)?,
                ))
            }
        }
    }
    match bound(nnf, product) {
        Some((_, literals)) if literals <= Nnf::MAX_SIZE => Ok(()),
        Some(_) | None => Err(TooLarge),
    }
}

// snippet: Simplification
/// Whether `literals` holds a literal and its opposite.
///
/// The set is sorted by atom name, so the two are neighbours.
pub(crate) fn complementary(literals: &Literals) -> bool {
    literals
        .iter()
        .zip(literals.iter().skip(1))
        .any(|(literal, next)| literal.name() == next.name())
}

/// The sets of `sets` without a complementary pair.
fn consistent(sets: BTreeSet<Literals>) -> BTreeSet<Literals> {
    sets.into_iter().filter(|set| !complementary(set)).collect()
}

/// The sets of `sets` that hold no other set of `sets`: subsumed sets add
/// nothing to the form.  Only a smaller set can be inside another one, so a
/// set is compared with the smaller ones only, found by sorting the sets by
/// size: quadratic in the worst case, but no comparison at all when the sets
/// all have one size.
fn minimal(sets: BTreeSet<Literals>) -> BTreeSet<Literals> {
    let mut by_size: Vec<&Literals> = sets.iter().collect();
    by_size.sort_by_key(|set| set.len());
    let subsumed: Vec<bool> = sets
        .iter()
        .map(|set| {
            by_size
                .iter()
                .take_while(|other| other.len() < set.len())
                .any(|other| other.is_subset(set))
        })
        .collect();
    sets.into_iter()
        .zip(subsumed)
        .filter_map(|(set, gone)| (!gone).then_some(set))
        .collect()
}
// end snippet

/// Whether every literal of `literals` is true under `valuation`, `None`
/// when one has no value there.
fn all(literals: &Literals, valuation: &Valuation) -> Option<bool> {
    literals.iter().try_fold(true, |every, literal| {
        Some(every & literal.eval(valuation)?)
    })
}

/// Whether every literal of `literals` is false under `valuation`, `None`
/// when one has no value there.
fn all_false(literals: &Literals, valuation: &Valuation) -> Option<bool> {
    literals.iter().try_fold(true, |every, literal| {
        Some(every & !literal.eval(valuation)?)
    })
}

/// Prints `sets` joined by `outer`, the literals of each by `inner`, each set
/// parenthesised when `parenthesise` and it has several literals; `empty`
/// when there are no sets.
fn print(
    f: &mut fmt::Formatter<'_>,
    sets: &BTreeSet<Literals>,
    (outer, inner, parenthesise): (&str, &str, bool),
    empty: &str,
) -> fmt::Result {
    if sets.is_empty() {
        return f.write_str(empty);
    }
    let printed: Vec<String> = sets
        .iter()
        .map(|set| {
            let literals: Vec<String> = set.iter().map(ToString::to_string).collect();
            let joined = literals.join(inner);
            if parenthesise && set.len() > 1 {
                format!("({joined})")
            } else {
                joined
            }
        })
        .collect();
    f.write_str(&printed.join(outer))
}

impl fmt::Display for Dnf {
    /// Prints in the concrete syntax of [`PropFormula`], `⊥` for the empty
    /// disjunction, which it has no constant for.  A long conjunction prints
    /// higher than [`PropFormula::MAX_HEIGHT`], and then does not parse back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        print(f, &self.conjunctions, (" \\/ ", " /\\ ", false), FALSE)
    }
}

impl fmt::Display for Cnf {
    /// Prints in the concrete syntax of [`PropFormula`], `⊤` for the empty
    /// conjunction, which it has no constant for.  A long clause prints
    /// higher than [`PropFormula::MAX_HEIGHT`], and then does not parse back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        print(f, &self.clauses, (" /\\ ", " \\/ ", true), TRUE)
    }
}

#[cfg(test)]
mod tests {
    use super::{Cnf, Dnf};
    use crate::normal_form::{Nnf, TooLarge};
    use crate::syntax::PropFormula as F;

    /// Parses `text`.
    fn parse(text: &str) -> F {
        text.parse().unwrap()
    }

    /// The unsimplified DNF and CNF of `text`, by distribution, printed.
    fn distributed(text: &str) -> (String, String) {
        let nnf = Nnf::try_from(&parse(text)).unwrap();
        (
            Dnf::by_distribution(&nnf).unwrap().to_string(),
            Cnf::by_distribution(&nnf).unwrap().to_string(),
        )
    }

    #[test]
    fn the_truth_table_gives_one_conjunction_per_true_row() {
        let dnf = Dnf::from_truth_table(&parse("p => q")).unwrap();
        assert_eq!(dnf.to_string(), r"~p /\ ~q \/ ~p /\ q \/ p /\ q");
        let none = Dnf::from_truth_table(&parse(r"p /\ ~p")).unwrap();
        assert_eq!(none.to_string(), "\u{22a5}");
    }

    /// The pair of printed forms, for comparison with [`distributed`].
    fn pair(dnf: &str, cnf: &str) -> (String, String) {
        (dnf.to_owned(), cnf.to_owned())
    }

    #[test]
    fn distribution_multiplies_out() {
        assert_eq!(
            distributed(r"(p \/ q) /\ (r \/ s)"),
            pair(
                r"p /\ r \/ p /\ s \/ q /\ r \/ q /\ s",
                r"(p \/ q) /\ (r \/ s)"
            )
        );
        assert_eq!(
            distributed(r"p /\ q \/ r"),
            pair(r"p /\ q \/ r", r"(p \/ r) /\ (q \/ r)")
        );
    }

    #[test]
    fn sets_merge_repeated_literals() {
        assert_eq!(
            distributed(r"p /\ (p \/ q)"),
            pair(r"p \/ p /\ q", r"p /\ (p \/ q)")
        );
    }

    #[test]
    fn simplification_drops_complementary_sets() {
        let dnf = Dnf::try_from(&parse(r"p /\ ~p \/ q")).unwrap();
        assert_eq!(dnf.to_string(), "q");
        assert_eq!(
            Dnf::try_from(&parse(r"p /\ ~p")).unwrap().to_string(),
            "\u{22a5}"
        );
        // The pair need not come first: other atoms sort around it.
        assert_eq!(
            Dnf::try_from(&parse(r"p /\ q /\ ~q /\ r"))
                .unwrap()
                .to_string(),
            "\u{22a5}"
        );
        assert_eq!(
            Cnf::try_from(&parse(r"p \/ ~p")).unwrap().to_string(),
            "\u{22a4}"
        );
        let cnf = Cnf::try_from(&parse(r"(p \/ ~p) /\ q")).unwrap();
        assert_eq!(cnf.to_string(), "q");
    }

    #[test]
    fn simplification_drops_subsumed_sets() {
        let dnf = Dnf::try_from(&parse(r"p \/ p /\ q")).unwrap();
        assert_eq!(dnf.to_string(), "p");
        let cnf = Cnf::try_from(&parse(r"p /\ (p \/ q)")).unwrap();
        assert_eq!(cnf.to_string(), "p");
        // Neither holds the other: both stay.
        let both = Dnf::try_from(&parse(r"p /\ q \/ p /\ r")).unwrap();
        assert_eq!(both.to_string(), r"p /\ q \/ p /\ r");
    }

    /// 16 atoms make a table of `2^20` cells, the most it reads; 17 atoms
    /// are refused before the first row.
    #[test]
    fn the_truth_table_past_the_limit_is_too_large() {
        let atoms = |count: usize| (0..count).map(|index| F::atom(format!("p{index}")));
        let sixteen = F::and_all(atoms(16)).unwrap();
        assert_eq!(
            Dnf::from_truth_table(&sixteen)
                .unwrap()
                .conjunctions()
                .len(),
            1
        );
        let seventeen = F::and_all(atoms(17)).unwrap();
        assert_eq!(Dnf::from_truth_table(&seventeen), Err(TooLarge));
    }

    /// 21 disjunctions of two atoms make `2^21` conjunctions of 21 literals:
    /// refused before any is built.
    #[test]
    fn distribution_past_the_limit_is_too_large() {
        let count: usize = 21;
        let pairs: Vec<String> = (0..count)
            .map(|index| format!(r"(p{index} \/ q{index})"))
            .collect();
        let nnf = Nnf::try_from(&parse(&pairs.join(r" /\ "))).unwrap();
        assert_eq!(Dnf::by_distribution(&nnf), Err(TooLarge));
        let _cnf = Cnf::by_distribution(&nnf).unwrap();
    }
}
