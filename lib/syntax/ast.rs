use alloc::rc::Rc;
use core::fmt;

use crate::syntax::lexer::is_identifier;
use crate::syntax::{InvalidName, Shared, TooDeep};

/// Name of a propositional variable.
pub type Var = String;

// snippet: Formula
/// Representation for propositional logic formulas.
// hide
///
/// Every variant is `#[non_exhaustive]` (RFC 2008): outside this crate a
/// formula can be matched on but not built by naming a variant, so the
/// constructors below are the only way to build one.  The enum itself is left
/// exhaustive, so external matches still get the six cases checked.
///
/// This is weaker than an OCaml `private` type: a match through `&mut`
/// reaches the fields, and writing to them skips the checks of the
/// constructors.  Only change a formula by building a new one.
///
/// No formula is higher than [`PropFormula::MAX_HEIGHT`]: the constructors
/// refuse to build one, so the derived traits, which recurse once per level,
/// never run out of stack.  The height is not stored: a constructor walks its
/// operands to check it, in time linear in their number of distinct nodes.
///
/// Operands are shared [`Rc`]s, so a formula that reuses a subformula takes
/// memory linear in its number of distinct nodes, and a formula cannot cross
/// threads (it is neither `Send` nor `Sync`).  Walks that remember the nodes
/// they have seen (the height, [`PropFormula::atoms`], the normal forms)
/// take time linear in the distinct nodes too.  The others visit a shared
/// node once per path to it, in time linear in the size of the formula as a
/// tree, which can be exponential in its number of nodes: `p` conjoined with
/// itself 64 times has 65 nodes and `2^64` paths.  They are
/// [`PropFormula::eval`], [`fmt::Display`], and the derived `Debug`, `Hash`
/// and `PartialEq` (which stops early on operands that are one node).
// end hide
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
// hide
#[expect(
    clippy::exhaustive_enums,
    reason = "exhaustive on purpose: external matches check the six cases"
)]
// end hide
pub enum PropFormula {
    /// A propositional variable.
    #[non_exhaustive]
    Atom {
        // hide
        /// Its name, an identifier of the concrete syntax.
        // end hide
        name: Var,
    },
    /// Logical negation.
    #[non_exhaustive]
    Not {
        // hide
        /// The negated formula.
        // end hide
        formula: Rc<Self>,
    },
    /// Logical conjunction (AND).
    #[non_exhaustive]
    And {
        // hide
        /// Left operand.
        // end hide
        lhs: Rc<Self>,
        // hide
        /// Right operand.
        // end hide
        rhs: Rc<Self>,
    },
    /// Logical disjunction (OR).
    #[non_exhaustive]
    Or {
        // hide
        /// Left operand.
        // end hide
        lhs: Rc<Self>,
        // hide
        /// Right operand.
        // end hide
        rhs: Rc<Self>,
    },
    /// Implication.
    #[non_exhaustive]
    Implies {
        // hide
        /// The premise.
        // end hide
        lhs: Rc<Self>,
        // hide
        /// The conclusion.
        // end hide
        rhs: Rc<Self>,
    },
    /// Equivalence (if and only if).
    #[non_exhaustive]
    Iff {
        // hide
        /// Left operand.
        // end hide
        lhs: Rc<Self>,
        // hide
        /// Right operand.
        // end hide
        rhs: Rc<Self>,
    },
}
// end snippet

impl PropFormula {
    /// Height past which the constructors refuse to build a formula.
    ///
    /// Printing, cloning, comparing, hashing and dropping a formula recurse
    /// once per level, and parsing its printed form recurses about eight calls
    /// per parenthesis.  At this height all of them fit, with room to spare,
    /// in the 2 MiB stack of a test thread of a debug build: there the parser
    /// overflows near 480 nested parentheses, `Display` near 2 900 levels
    /// (measured with Rust 1.100).  Build long conjunctions and disjunctions
    /// with [`PropFormula::and_all`] and [`PropFormula::or_all`], whose height
    /// grows with the logarithm of the number of operands.
    pub const MAX_HEIGHT: usize = 256;

    /// Number of connectives on the longest path from the root to an atom:
    /// 0 for an atom.
    ///
    /// Computed by walking the formula, in time linear in its number of
    /// distinct nodes: a shared subformula is visited once.  The walk recurses
    /// at most [`PropFormula::MAX_HEIGHT`] deep.
    #[must_use]
    pub fn height(&self) -> usize {
        self.height_in(&mut Shared::new())
    }

    /// The height, with the heights of the shared subformulas met so far.
    fn height_in(&self, shared: &mut Shared<usize>) -> usize {
        let mut operand = |formula: &Rc<Self>| shared.visit(formula, Self::height_in);
        match self {
            Self::Atom { .. } => 0,
            Self::Not { formula } => operand(formula).saturating_add(1),
            Self::And { lhs, rhs }
            | Self::Or { lhs, rhs }
            | Self::Implies { lhs, rhs }
            | Self::Iff { lhs, rhs } => operand(lhs).max(operand(rhs)).saturating_add(1),
        }
    }

    /// Checks that a node can go above operands at most `operand` high.
    const fn room_above(operand: usize) -> Result<(), TooDeep> {
        if operand < Self::MAX_HEIGHT {
            Ok(())
        } else {
            Err(TooDeep)
        }
    }

    /// Unwraps the result of a `try_` constructor, for the infallible one.
    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the infallible constructors document this panic; their try_ versions return the error"
    )]
    fn or_panic<T, E>(result: Result<T, E>) -> T
    where
        E: fmt::Display,
    {
        match result {
            Ok(built) => built,
            Err(error) => panic!("{error}"),
        }
    }

    // snippet: Atom checks
    /// Creates an atomic formula from a name.
    ///
    /// # Panics
    ///
    /// Panics if `name` is not an identifier of the concrete syntax — a letter
    /// or `_`, then letters, digits or `_` — since the atom would not print as
    /// something that parses back to it.  [`PropFormula::try_atom`] is the
    /// fallible version, for names that come from input.
    #[must_use]
    #[track_caller]
    pub fn atom<N>(name: N) -> Self
    where
        N: Into<Var>,
    {
        Self::or_panic(Self::try_atom(name))
    }

    /// Creates an atomic formula from a name, if it is an identifier of the
    /// concrete syntax.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidName`] when `name` is not a letter or `_` followed by
    /// letters, digits or `_`.
    pub fn try_atom<N>(name: N) -> Result<Self, InvalidName>
    where
        N: Into<Var>,
    {
        let var: Var = name.into();
        if is_identifier(&var) {
            Ok(Self::Atom { name: var })
        } else {
            Err(InvalidName { name: var })
        }
    }
    // end snippet

    /// Creates a negated formula.
    ///
    /// # Panics
    ///
    /// Panics if the result would be higher than [`PropFormula::MAX_HEIGHT`];
    /// [`PropFormula::try_not`] is the fallible version.
    #[must_use]
    #[track_caller]
    #[expect(
        clippy::should_implement_trait,
        reason = "named after the connective, like `and` and `or`, which have no operator trait"
    )]
    pub fn not(formula: Self) -> Self {
        Self::or_panic(Self::try_not(formula))
    }

    /// Creates a negated formula, if it is not higher than
    /// [`PropFormula::MAX_HEIGHT`].
    ///
    /// # Errors
    ///
    /// Returns [`TooDeep`] when `formula` is already [`PropFormula::MAX_HEIGHT`]
    /// high.
    pub fn try_not(formula: Self) -> Result<Self, TooDeep> {
        Self::room_above(formula.height())?;
        Ok(Self::Not {
            formula: Rc::new(formula),
        })
    }

    /// Creates a conjunctive formula.
    ///
    /// # Panics
    ///
    /// Panics if the result would be higher than [`PropFormula::MAX_HEIGHT`];
    /// [`PropFormula::try_and`] is the fallible version.
    #[must_use]
    #[track_caller]
    pub fn and(lhs: Self, rhs: Self) -> Self {
        Self::or_panic(Self::try_and(lhs, rhs))
    }

    /// Creates a conjunctive formula, if it is not higher than
    /// [`PropFormula::MAX_HEIGHT`].
    ///
    /// # Errors
    ///
    /// Returns [`TooDeep`] when an operand is already
    /// [`PropFormula::MAX_HEIGHT`] high.
    pub fn try_and(lhs: Self, rhs: Self) -> Result<Self, TooDeep> {
        Self::room_above(lhs.height().max(rhs.height()))?;
        Ok(Self::And {
            lhs: Rc::new(lhs),
            rhs: Rc::new(rhs),
        })
    }

    /// Creates a disjunctive formula.
    ///
    /// # Panics
    ///
    /// Panics if the result would be higher than [`PropFormula::MAX_HEIGHT`];
    /// [`PropFormula::try_or`] is the fallible version.
    #[must_use]
    #[track_caller]
    pub fn or(lhs: Self, rhs: Self) -> Self {
        Self::or_panic(Self::try_or(lhs, rhs))
    }

    /// Creates a disjunctive formula, if it is not higher than
    /// [`PropFormula::MAX_HEIGHT`].
    ///
    /// # Errors
    ///
    /// Returns [`TooDeep`] when an operand is already
    /// [`PropFormula::MAX_HEIGHT`] high.
    pub fn try_or(lhs: Self, rhs: Self) -> Result<Self, TooDeep> {
        Self::room_above(lhs.height().max(rhs.height()))?;
        Ok(Self::Or {
            lhs: Rc::new(lhs),
            rhs: Rc::new(rhs),
        })
    }

    // snippet: Implication and equivalence
    /// Creates an implication formula, `lhs => rhs`.
    ///
    /// It is kept as such, not rewritten into `~lhs \/ rhs`: the procedures
    /// that consume formulas have rules of their own for it.
    // hide
    ///
    /// # Panics
    ///
    /// Panics if the result would be higher than [`PropFormula::MAX_HEIGHT`];
    /// [`PropFormula::try_implies`] is the fallible version.
    // end hide
    #[must_use]
    // hide
    #[track_caller]
    // end hide
    pub fn implies(lhs: Self, rhs: Self) -> Self {
        Self::or_panic(Self::try_implies(lhs, rhs))
    }

    /// Creates an equivalence formula, `lhs <=> rhs`.
    ///
    /// It is kept as such, not rewritten into `(lhs => rhs) /\ (rhs => lhs)`,
    /// which would mention each operand twice and double the size of the
    /// formula at every nested `<=>`.
    // hide
    ///
    /// # Panics
    ///
    /// Panics if the result would be higher than [`PropFormula::MAX_HEIGHT`];
    /// [`PropFormula::try_iff`] is the fallible version.
    // end hide
    #[must_use]
    // hide
    #[track_caller]
    // end hide
    pub fn iff(lhs: Self, rhs: Self) -> Self {
        Self::or_panic(Self::try_iff(lhs, rhs))
    }
    // end snippet

    /// Creates an implication formula, if it is not higher than
    /// [`PropFormula::MAX_HEIGHT`].
    ///
    /// # Errors
    ///
    /// Returns [`TooDeep`] when the result would be higher than
    /// [`PropFormula::MAX_HEIGHT`].
    pub fn try_implies(lhs: Self, rhs: Self) -> Result<Self, TooDeep> {
        Self::room_above(lhs.height().max(rhs.height()))?;
        Ok(Self::Implies {
            lhs: Rc::new(lhs),
            rhs: Rc::new(rhs),
        })
    }

    /// Creates an iff formula, if it is not higher than
    /// [`PropFormula::MAX_HEIGHT`].
    ///
    /// # Errors
    ///
    /// Returns [`TooDeep`] when the result would be higher than
    /// [`PropFormula::MAX_HEIGHT`].
    pub fn try_iff(lhs: Self, rhs: Self) -> Result<Self, TooDeep> {
        Self::room_above(lhs.height().max(rhs.height()))?;
        Ok(Self::Iff {
            lhs: Rc::new(lhs),
            rhs: Rc::new(rhs),
        })
    }

    /// Conjunction of `formulas`, in order, as a balanced tree: `n` operands
    /// add about `log2(n)` to the height, where a chain of [`PropFormula::and`]
    /// would add `n - 1`.  `None` when there are no operands.
    ///
    /// # Panics
    ///
    /// Panics if the result would be higher than [`PropFormula::MAX_HEIGHT`];
    /// [`PropFormula::try_and_all`] is the fallible version.
    #[must_use]
    #[track_caller]
    pub fn and_all<I>(formulas: I) -> Option<Self>
    where
        I: IntoIterator<Item = Self>,
    {
        Self::or_panic(Self::try_and_all(formulas))
    }

    /// Conjunction of `formulas` as a balanced tree, as [`PropFormula::and_all`],
    /// if it is not higher than [`PropFormula::MAX_HEIGHT`].
    ///
    /// # Errors
    ///
    /// Returns [`TooDeep`] when the result would be higher than
    /// [`PropFormula::MAX_HEIGHT`].
    pub fn try_and_all<I>(formulas: I) -> Result<Option<Self>, TooDeep>
    where
        I: IntoIterator<Item = Self>,
    {
        Self::balanced(formulas, Self::try_and)
    }

    /// Disjunction of `formulas`, in order, as a balanced tree: `n` operands
    /// add about `log2(n)` to the height, where a chain of [`PropFormula::or`]
    /// would add `n - 1`.  `None` when there are no operands.
    ///
    /// # Panics
    ///
    /// Panics if the result would be higher than [`PropFormula::MAX_HEIGHT`];
    /// [`PropFormula::try_or_all`] is the fallible version.
    #[must_use]
    #[track_caller]
    pub fn or_all<I>(formulas: I) -> Option<Self>
    where
        I: IntoIterator<Item = Self>,
    {
        Self::or_panic(Self::try_or_all(formulas))
    }

    /// Disjunction of `formulas` as a balanced tree, as [`PropFormula::or_all`],
    /// if it is not higher than [`PropFormula::MAX_HEIGHT`].
    ///
    /// # Errors
    ///
    /// Returns [`TooDeep`] when the result would be higher than
    /// [`PropFormula::MAX_HEIGHT`].
    pub fn try_or_all<I>(formulas: I) -> Result<Option<Self>, TooDeep>
    where
        I: IntoIterator<Item = Self>,
    {
        Self::balanced(formulas, Self::try_or)
    }

    /// Combines `formulas` pairwise, layer by layer, keeping their order.
    fn balanced<I>(
        formulas: I,
        combine: fn(Self, Self) -> Result<Self, TooDeep>,
    ) -> Result<Option<Self>, TooDeep>
    where
        I: IntoIterator<Item = Self>,
    {
        let mut layer: Vec<Self> = formulas.into_iter().collect();
        while layer.len() > 1 {
            let mut next = Vec::with_capacity(layer.len().div_ceil(2));
            let mut operands = layer.into_iter();
            while let Some(lhs) = operands.next() {
                next.push(match operands.next() {
                    Some(rhs) => combine(lhs, rhs)?,
                    None => lhs,
                });
            }
            layer = next;
        }
        Ok(layer.pop())
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash as _, Hasher as _};
    use std::hash::DefaultHasher;

    use super::PropFormula as F;
    use crate::syntax::{InvalidName, TooDeep};

    #[test]
    fn atom_names_must_be_identifiers() {
        assert_eq!(
            F::try_atom("_x1"),
            Ok(F::Atom {
                name: "_x1".to_owned()
            })
        );
        assert_eq!(
            F::try_atom("a \\/ b"),
            Err(InvalidName {
                name: "a \\/ b".to_owned()
            })
        );
    }

    /// The shapes of a formula exactly [`F::MAX_HEIGHT`] high: a left and a
    /// right spine of conjunctions, a chain of negations, right spines of
    /// implications and of equivalences, and a chain of `~(p => ...)`, whose
    /// printed form spends a `~` and a parenthesis on every two levels.
    fn tallest() -> [F; 6] {
        let p = || F::atom("p");
        let mut left = p();
        let mut right = p();
        let mut negations = p();
        let mut implications = p();
        let mut equivalences = p();
        for _ in 0..F::MAX_HEIGHT {
            left = F::and(left, p());
            right = F::and(p(), right);
            negations = F::not(negations);
            implications = F::implies(p(), implications);
            equivalences = F::iff(p(), equivalences);
        }
        let mut negated_implications = p();
        for _ in (0..F::MAX_HEIGHT).step_by(2) {
            negated_implications = F::not(F::implies(p(), negated_implications));
        }
        [
            left,
            right,
            negations,
            implications,
            equivalences,
            negated_implications,
        ]
    }

    /// `p` doubled `count` times: about `2 * count` nodes, `2^count` paths.
    fn doubled(count: usize) -> F {
        (0..count).fold(F::atom("p"), |half, _| F::and(half.clone(), half))
    }

    /// 64 doublings: 2^64 paths, so a walk along every path never ends.
    #[test]
    fn constructors_visit_a_shared_subformula_once() {
        let formula = doubled(64);
        assert_eq!(formula.height(), 64);
    }

    #[test]
    fn height_counts_the_connectives_on_the_longest_path() {
        let [p, q] = ["p", "q"].map(F::atom);
        assert_eq!(p.height(), 0);
        assert_eq!(F::not(p.clone()).height(), 1);
        assert_eq!(F::and(F::not(p.clone()), q.clone()).height(), 2);
        assert_eq!(F::implies(p.clone(), q.clone()).height(), 1);
        assert_eq!(F::iff(F::not(p), q).height(), 2);
    }

    /// The bug the limit is for: these used to overflow the stack of a test
    /// thread from a few thousand levels on (`Display` first, near 2 900).
    #[test]
    fn the_tallest_formulas_print_clone_compare_hash_and_drop() {
        for formula in tallest() {
            assert_eq!(formula.height(), F::MAX_HEIGHT);
            let copy = formula.clone();
            assert_eq!(copy, formula);
            let [hash, copy_hash] = [&formula, &copy].map(|each| {
                let mut hasher = DefaultHasher::new();
                each.hash(&mut hasher);
                hasher.finish()
            });
            assert_eq!(hash, copy_hash);
            assert!(format!("{formula:?}").contains("Atom"));
            assert_eq!(formula.to_string().parse::<F>(), Ok(formula));
        }
    }

    #[test]
    fn constructors_refuse_to_go_past_the_limit() {
        let p = F::atom("p");
        for formula in tallest() {
            assert_eq!(F::try_not(formula.clone()), Err(TooDeep));
            assert_eq!(F::try_and(formula.clone(), p.clone()), Err(TooDeep));
            assert_eq!(F::try_or(p.clone(), formula.clone()), Err(TooDeep));
            assert_eq!(F::try_implies(formula.clone(), p.clone()), Err(TooDeep));
            assert_eq!(F::try_iff(p.clone(), formula), Err(TooDeep));
        }
    }

    #[test]
    #[should_panic(expected = "higher than PropFormula::MAX_HEIGHT")]
    fn and_panics_past_the_limit() {
        let [left, ..] = tallest();
        let _formula = F::and(left, F::atom("p"));
    }

    #[test]
    fn and_all_builds_a_balanced_tree_in_order() {
        let atoms = |count: usize| (0..count).map(|index| F::atom(format!("p{index}")));
        assert_eq!(F::and_all(atoms(0)), None);
        assert_eq!(F::and_all(atoms(1)), Some(F::atom("p0")));
        assert_eq!(
            F::and_all(atoms(3)),
            Some(F::and(F::and(F::atom("p0"), F::atom("p1")), F::atom("p2")))
        );

        // A chain of 100 000 conjunctions is 99 999 high; balanced, it is 17.
        let conjunction = F::and_all(atoms(100_000)).unwrap();
        assert_eq!(conjunction.height(), 17);
        assert_eq!(conjunction.to_string().parse::<F>(), Ok(conjunction));

        let disjunction = F::or_all(atoms(5)).unwrap();
        assert_eq!(disjunction.height(), 3);
        assert_eq!(F::try_or_all(tallest()), Err(TooDeep));
    }

    #[test]
    #[should_panic(expected = "not a valid atom name")]
    fn atom_panics_on_a_name_that_would_not_parse_back() {
        let _formula: F = F::atom("a \\/ b");
    }
}
