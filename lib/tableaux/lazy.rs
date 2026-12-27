use alloc::collections::BTreeMap;
use alloc::rc::Rc;

use super::model;
use crate::logic::{ProofStatus, Prover, SatStatus};
use crate::semantics::{negative, positive, Sign, Signed, Valuation};
use crate::syntax::PropFormula;

// snippet: Signed formulas
/// A formula with a sign.
///
/// Signs stand in for negation: the rules never build `~formula`, they flip
/// the sign instead, and borrow every subformula from the input.
type SignedFormula<'formula> = Signed<&'formula PropFormula>;

/// What a signed formula does to its branch.
#[derive(Debug)]
enum Rule<'formula> {
    /// A literal, a signed atom's name: the branch holds it, and closes if it
    /// holds its opposite.
    Literal(Signed<&'formula str>),
    /// An α-rule: the branch gets all of these.
    Alpha(Vec<SignedFormula<'formula>>),
    /// A β-rule: the branch splits, but not yet.
    Beta(Beta<'formula>),
    /// A contradiction: the branch closes.
    Closed,
}
// end snippet

/// Whether `first` and `second` are one formula: two atoms of one name, or
/// two nodes of one connective that share their operands.
///
/// `F::and(f.clone(), f)` puts two copies of `f` under the new node, and the
/// copies share the operands of `f`, so comparing one level down catches
/// every such doubling without walking the formula.  Equal formulas built
/// apart, which share nothing, count as different.
fn same(first: &PropFormula, second: &PropFormula) -> bool {
    match (first, second) {
        (PropFormula::Atom { name }, PropFormula::Atom { name: other }) => name == other,
        (PropFormula::Not { formula }, PropFormula::Not { formula: other }) => {
            Rc::ptr_eq(formula, other)
        }
        (
            PropFormula::And { lhs, rhs },
            PropFormula::And {
                lhs: left,
                rhs: right,
            },
        )
        | (
            PropFormula::Or { lhs, rhs },
            PropFormula::Or {
                lhs: left,
                rhs: right,
            },
        )
        | (
            PropFormula::Implies { lhs, rhs },
            PropFormula::Implies {
                lhs: left,
                rhs: right,
            },
        )
        | (
            PropFormula::Iff { lhs, rhs },
            PropFormula::Iff {
                lhs: left,
                rhs: right,
            },
        ) => Rc::ptr_eq(lhs, left) && Rc::ptr_eq(rhs, right),
        (
            PropFormula::Atom { .. }
            | PropFormula::Not { .. }
            | PropFormula::And { .. }
            | PropFormula::Or { .. }
            | PropFormula::Implies { .. }
            | PropFormula::Iff { .. },
            _,
        ) => false,
    }
}

// snippet: Expansion rules
/// The rule that expands `signed`.
fn rule(signed: SignedFormula<'_>) -> Rule<'_> {
    let sign = signed.sign();
    match (sign, *signed.value()) {
        (_, PropFormula::Atom { name }) => Rule::Literal(Signed::new(sign, name)),
        (_, PropFormula::Not { formula: negated }) => {
            Rule::Alpha(vec![Signed::new(!sign, negated)])
        }
        // Both operands are one formula: keep one copy, never split.
        (_, PropFormula::And { lhs, rhs } | PropFormula::Or { lhs, rhs }) if same(lhs, rhs) => {
            Rule::Alpha(vec![Signed::new(sign, lhs)])
        }
        // `f => f` and `f <=> f` hold, whatever `f` is.
        (Sign::Positive, PropFormula::Implies { lhs, rhs } | PropFormula::Iff { lhs, rhs })
            if same(lhs, rhs) =>
        {
            Rule::Alpha(vec![])
        }
        (Sign::Negative, PropFormula::Implies { lhs, rhs } | PropFormula::Iff { lhs, rhs })
            if same(lhs, rhs) =>
        {
            Rule::Closed
        }
        (Sign::Positive, PropFormula::And { lhs, rhs })
        | (Sign::Negative, PropFormula::Or { lhs, rhs }) => {
            Rule::Alpha(vec![Signed::new(sign, lhs), Signed::new(sign, rhs)])
        }
        (Sign::Negative, PropFormula::Implies { lhs, rhs }) => {
            Rule::Alpha(vec![positive(lhs), negative(rhs)])
        }
        (Sign::Positive, PropFormula::Or { lhs, rhs }) => Rule::Beta(Beta::Or(lhs, rhs)),
        (Sign::Negative, PropFormula::And { lhs, rhs }) => Rule::Beta(Beta::NotAnd(lhs, rhs)),
        (Sign::Positive, PropFormula::Implies { lhs, rhs }) => Rule::Beta(Beta::Implies(lhs, rhs)),
        (Sign::Positive, PropFormula::Iff { lhs, rhs }) => Rule::Beta(Beta::Iff(lhs, rhs)),
        (Sign::Negative, PropFormula::Iff { lhs, rhs }) => Rule::Beta(Beta::NotIff(lhs, rhs)),
    }
}
// end snippet

// snippet: β-formulas
/// The two sides of a β-rule.
type Split<'formula> = (Vec<SignedFormula<'formula>>, Vec<SignedFormula<'formula>>);

/// A β-formula, one variant per row of the β table: nothing else fits.
///
/// It borrows the two operands and stays put until the branch splits on it,
/// when [`Beta::sides`] builds the two sides.
#[derive(Debug, Clone, Copy)]
enum Beta<'formula> {
    /// `T(A ∨ B)`: `T A` | `T B`.
    Or(&'formula PropFormula, &'formula PropFormula),
    /// `F(A ∧ B)`: `F A` | `F B`.
    NotAnd(&'formula PropFormula, &'formula PropFormula),
    /// `T(A ⇒ B)`: `F A` | `T B`.
    Implies(&'formula PropFormula, &'formula PropFormula),
    /// `T(A ⇔ B)`: `T A, T B` | `F A, F B`.
    Iff(&'formula PropFormula, &'formula PropFormula),
    /// `F(A ⇔ B)`: `T A, F B` | `F A, T B`.
    NotIff(&'formula PropFormula, &'formula PropFormula),
}

impl<'formula> Beta<'formula> {
    /// The two sides of the split, left first.
    fn sides(self) -> Split<'formula> {
        match self {
            Self::Or(lhs, rhs) => (vec![positive(lhs)], vec![positive(rhs)]),
            Self::NotAnd(lhs, rhs) => (vec![negative(lhs)], vec![negative(rhs)]),
            Self::Implies(lhs, rhs) => (vec![negative(lhs)], vec![positive(rhs)]),
            Self::Iff(lhs, rhs) => (
                vec![positive(lhs), positive(rhs)],
                vec![negative(lhs), negative(rhs)],
            ),
            Self::NotIff(lhs, rhs) => (
                vec![positive(lhs), negative(rhs)],
                vec![negative(lhs), positive(rhs)],
            ),
        }
    }
}
// end snippet

// snippet: Branches
/// The literals of a branch, as an assignment: the sign of each atom, by
/// name.
///
/// Not a set of part 3's `Literal`s: the names are borrowed from the
/// formula, and an atom has one sign, so a branch never holds a literal and
/// its opposite: it closes instead.
type Assignment<'formula> = BTreeMap<&'formula str, Sign>;

/// A branch of the tableau being expanded.
#[derive(Debug, Clone)]
struct Branch<'formula> {
    /// Signed formulas not looked at yet; the β-formulas among them move to
    /// `deferred` when popped.
    pending: Vec<SignedFormula<'formula>>,
    /// The β-formulas met, put off until no α-rule is left, to split late.
    deferred: Vec<Beta<'formula>>,
    /// The literals on the branch: the sign of each atom it holds.
    literals: Assignment<'formula>,
}

/// Where a branch stands once expanded as far as it goes without splitting.
#[derive(Debug)]
enum Expanded<'formula> {
    /// It holds a literal and its opposite.
    Closed,
    /// It is fully expanded and open: its literals describe a model.
    Open,
    /// It must split on this β-rule to go on.
    Split(Split<'formula>),
}

impl<'formula> Branch<'formula> {
    /// Expands the branch as far as it goes without splitting.
    fn expand(&mut self) -> Expanded<'formula> {
        while let Some(signed) = self.pending.pop() {
            match rule(signed) {
                Rule::Literal(literal) => {
                    let sign = literal.sign();
                    if self.literals.insert(literal.value(), sign) == Some(!sign) {
                        return Expanded::Closed;
                    }
                }
                Rule::Alpha(parts) => self.pending.extend(parts),
                Rule::Beta(beta) => self.deferred.push(beta),
                Rule::Closed => return Expanded::Closed,
            }
        }
        self.deferred
            .pop()
            .map_or(Expanded::Open, |beta| Expanded::Split(beta.sides()))
    }
}

/// The literals of an open branch of the tableau of `signed`, the first found
/// depth first, or `None` when every branch closes; with the number of
/// expansions on the way: the root, and each side of a split explored.
fn open_branch(signed: SignedFormula<'_>) -> (Option<Assignment<'_>>, usize) {
    let mut expanded: usize = 0;
    let mut branches = vec![Branch {
        pending: vec![signed],
        deferred: Vec::new(),
        literals: BTreeMap::new(),
    }];
    while let Some(mut branch) = branches.pop() {
        expanded = expanded.saturating_add(1);
        match branch.expand() {
            Expanded::Closed => {}
            Expanded::Open => return (Some(branch.literals), expanded),
            Expanded::Split((left, right)) => {
                let mut other = branch.clone();
                other.pending = right;
                branch.pending = left;
                branches.push(other);
                branches.push(branch);
            }
        }
    }
    (None, expanded)
}
// end snippet

// snippet: Tableaux
/// The tableaux of a formula as a [`Prover`].
///
/// Each question grows a tableau depth first, closing branches as soon as
/// they hold a literal and its opposite, and stops at the first branch left
/// open: [`Prover::sat`] expands the formula, [`Prover::prove`] its
/// negation.  Branches are an explicit stack, so a wide tableau does not grow
/// the call stack.
#[derive(Debug, Clone)]
pub struct Tableaux {
    /// The formula decided.
    formula: PropFormula,
    /// The number of expansions so far.
    expansions: usize,
}

impl Tableaux {
    /// The tableaux of `formula`.
    #[must_use]
    pub const fn new(formula: PropFormula) -> Self {
        Self {
            formula,
            expansions: 0,
        }
    }

    /// The number of expansions the questions have made so far, what the
    /// answers have cost: one for the root of each tableau, and one for each
    /// side of a split explored.
    #[must_use]
    pub const fn expansions(&self) -> usize {
        self.expansions
    }

    /// The valuation of an open branch of the tableau of the formula with
    /// `sign`, or `None` when it closes.
    fn open(&mut self, sign: Sign) -> Option<Valuation> {
        let (literals, expanded) = open_branch(Signed::new(sign, &self.formula));
        self.expansions = self.expansions.saturating_add(expanded);
        literals.map(|open| model(&self.formula, open))
    }
}

impl From<PropFormula> for Tableaux {
    /// [`Tableaux::new`].
    fn from(formula: PropFormula) -> Self {
        Self::new(formula)
    }
}

impl Prover for Tableaux {
    fn sat(&mut self) -> SatStatus {
        self.open(Sign::Positive)
            .map_or(SatStatus::Unsat, SatStatus::Sat)
    }

    fn prove(&mut self) -> ProofStatus {
        self.open(Sign::Negative)
            .map_or(ProofStatus::Proved, ProofStatus::Countered)
    }
}
// end snippet

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{open_branch, Tableaux};
    use crate::logic::{ProofStatus, Prover as _, SatStatus};
    use crate::semantics::{positive, Sign, Signed, Valuation};
    use crate::syntax::PropFormula as F;

    /// The literals of the first open branch of `text` with `sign`,
    /// printed, or `None` when every branch closes.
    fn open(text: &str, sign: Sign) -> Option<Vec<String>> {
        let formula: F = text.parse().unwrap();
        open_branch(Signed::new(sign, &formula)).0.map(|literals| {
            literals
                .iter()
                .map(|(name, literal)| match literal {
                    Sign::Positive => (*name).to_owned(),
                    Sign::Negative => format!("~{name}"),
                })
                .collect()
        })
    }

    /// `formula` doubled `count` times with `combine`: `count` nodes, but a
    /// tree of `2^count` copies of `formula`.
    fn doubled(formula: F, count: usize, combine: fn(F, F) -> F) -> F {
        (0..count).fold(formula, |half, _| combine(half.clone(), half))
    }

    /// 64 doublings: a tableau that copied or split on them would never end.
    #[test]
    fn an_operand_shared_by_both_sides_is_expanded_once() {
        let contradiction: F = r"p /\ ~p".parse().unwrap();
        let mut disjunction = Tableaux::new(doubled(contradiction.clone(), 64, F::or));
        assert_eq!(disjunction.sat(), SatStatus::Unsat);
        let mut conjunction = Tableaux::new(doubled(contradiction, 64, F::and));
        assert_eq!(conjunction.sat(), SatStatus::Unsat);
        let excluded_middle: F = r"p \/ ~p".parse().unwrap();
        let mut valid = Tableaux::new(doubled(excluded_middle, 64, F::or));
        assert_eq!(valid.prove(), ProofStatus::Proved);
        // One expansion each: the root, closed.
        assert_eq!(
            (
                disjunction.expansions(),
                conjunction.expansions(),
                valid.expansions()
            ),
            (1, 1, 1)
        );
        // With evidence: the model needs the atoms, also found in one visit
        // per node.
        let mut atom = Tableaux::new(doubled(F::atom("p"), 64, F::and));
        let model = Valuation::from([("p".to_owned(), true)]);
        assert_eq!(atom.sat(), SatStatus::Sat(model));
        let counterexample = Valuation::from([("p".to_owned(), false)]);
        assert_eq!(atom.prove(), ProofStatus::Countered(counterexample));
    }

    /// 64 doublings by `<=>` and by `=>`: `f <=> f` and `f => f` hold
    /// whatever `f` is, so proving them takes one expansion, where splitting
    /// on the two copies would take `2^64`.
    #[test]
    fn an_equivalence_or_implication_of_one_operand_is_decided_at_once() {
        for combine in [F::iff, F::implies] {
            let mut valid = Tableaux::new(doubled(F::atom("p"), 64, combine));
            assert_eq!(valid.prove(), ProofStatus::Proved);
            assert_eq!(valid.expansions(), 1);
            assert!(matches!(valid.sat(), SatStatus::Sat(_)));
        }
    }

    /// The atoms an open branch leaves out can take either value: the
    /// formula holds with all of them false and with all of them true.
    #[rstest]
    #[case::disjunction(r"p \/ q")]
    #[case::implications(r"(p => q) /\ (r \/ s)")]
    #[case::equivalence(r"(p <=> q) \/ r")]
    #[case::negated_conjunction(r"~(p /\ q) \/ r")]
    fn the_atoms_off_an_open_branch_can_take_any_value(#[case] text: &str) {
        let formula: F = text.parse().unwrap();
        let literals = open_branch(positive(&formula)).0.unwrap();
        for free in [false, true] {
            let valuation: Valuation = formula
                .atoms()
                .into_iter()
                .map(|atom| {
                    let value = literals
                        .get(atom.as_str())
                        .map_or(free, |sign| *sign == Sign::Positive);
                    (atom, value)
                })
                .collect();
            assert_eq!(
                formula.eval(&valuation),
                Some(true),
                "atoms off the branch {free}"
            );
        }
    }

    #[test]
    fn alpha_rules_keep_one_branch() {
        assert_eq!(
            open(r"p /\ q", Sign::Positive),
            Some(vec!["p".to_owned(), "q".to_owned()])
        );
        assert_eq!(
            open(r"p \/ q", Sign::Negative),
            Some(vec!["~p".to_owned(), "~q".to_owned()])
        );
        assert_eq!(
            open("p => q", Sign::Negative),
            Some(vec!["p".to_owned(), "~q".to_owned()])
        );
        assert_eq!(open("~~p", Sign::Positive), Some(vec!["p".to_owned()]));
    }

    #[test]
    fn beta_rules_try_the_left_side_first() {
        assert_eq!(open(r"p \/ q", Sign::Positive), Some(vec!["p".to_owned()]));
        assert_eq!(open(r"p /\ q", Sign::Negative), Some(vec!["~p".to_owned()]));
        assert_eq!(open("p => q", Sign::Positive), Some(vec!["~p".to_owned()]));
        assert_eq!(
            open("p <=> q", Sign::Positive),
            Some(vec!["p".to_owned(), "q".to_owned()])
        );
        assert_eq!(
            open("p <=> q", Sign::Negative),
            Some(vec!["p".to_owned(), "~q".to_owned()])
        );
    }

    #[test]
    fn a_branch_closes_on_a_literal_and_its_opposite() {
        assert_eq!(open(r"p /\ ~p", Sign::Positive), None);
        // The left side closes, the right one stays open.
        assert_eq!(
            open(r"p /\ ~p \/ q", Sign::Positive),
            Some(vec!["q".to_owned()])
        );
        // Peirce's law: the tableau of its negation closes.
        assert_eq!(open("((p => q) => p) => p", Sign::Negative), None);
    }

    #[test]
    fn answers_come_with_evidence() {
        let mut implication = Tableaux::new("p => q".parse().unwrap());
        let atoms = |p_value, q_value| {
            Valuation::from([("p".to_owned(), p_value), ("q".to_owned(), q_value)])
        };
        // The open branch ~p leaves q free: false.
        assert_eq!(implication.sat(), SatStatus::Sat(atoms(false, false)));
        assert_eq!(
            implication.prove(),
            ProofStatus::Countered(atoms(true, false))
        );
    }

    /// A wide formula: 100 000 atoms, decided without deep recursion.
    #[test]
    fn a_hundred_thousand_atoms_need_no_deep_recursion() {
        let count: usize = 100_000;
        let atoms = || (0..count).map(|index| F::atom(format!("p{index}")));
        let mut conjunction = Tableaux::new(F::and_all(atoms()).unwrap());
        assert!(matches!(conjunction.sat(), SatStatus::Sat(_)));
        assert!(matches!(conjunction.prove(), ProofStatus::Countered(_)));
        let mut disjunction = Tableaux::new(F::or_all(atoms()).unwrap());
        assert!(matches!(disjunction.sat(), SatStatus::Sat(_)));
    }
}
