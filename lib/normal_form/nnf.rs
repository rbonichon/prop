//! Negation normal form: formulas where negation applies to atoms only.
//!
//! [`Nnf`] can only hold literals, conjunctions and disjunctions, so a value
//! of it is in negation normal form by construction: the procedures that need
//! one (DNF and CNF by distribution) take an [`Nnf`] and never check.

use alloc::rc::Rc;
use core::fmt;

use crate::normal_form::TooLarge;
use crate::semantics::{negative, positive, Signed, Valuation};
use crate::syntax::{PropFormula, Shared};

// snippet: Literal
/// An atom or its negation: a signed atom name, shared by the copies of the
/// literal.
pub type Literal = Signed<Rc<str>>;

impl Literal {
    /// The name of the atom, an identifier of the concrete syntax.
    #[must_use]
    pub fn name(&self) -> &str {
        self.value()
    }

    /// The truth value of the literal under `valuation`, `None` when its atom
    /// has no value there.
    #[must_use]
    pub fn eval(&self, valuation: &Valuation) -> Option<bool> {
        valuation
            .get(self.name())
            .map(|value| *value == self.is_positive())
    }
}
// end snippet

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.is_positive() {
            f.write_str("~")?;
        }
        f.write_str(self.name())
    }
}

// snippet: Nnf
/// A formula in negation normal form: literals combined by `/\` and `\/`.
// hide
///
/// The variants are `#[non_exhaustive]`: outside this crate an [`Nnf`] comes
/// from [`Nnf::try_from`] or [`Nnf::negation_of`], which bound its size by
/// [`Nnf::MAX_SIZE`] and its height by twice [`PropFormula::MAX_HEIGHT`] (a
/// `<=>` becomes two levels), so the derived traits do not run out of stack.
// end hide
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
// hide
#[expect(
    clippy::exhaustive_enums,
    reason = "exhaustive on purpose: external matches check the three cases"
)]
// end hide
pub enum Nnf {
    /// An atom or its negation.
    #[non_exhaustive]
    Literal(Literal),
    /// Conjunction.
    #[non_exhaustive]
    And(Rc<Self>, Rc<Self>),
    /// Disjunction.
    #[non_exhaustive]
    Or(Rc<Self>, Rc<Self>),
}
// end snippet

impl Nnf {
    /// The most nodes a normal form may have.
    ///
    /// The rules for `<=>` use both operands twice, so a chain of `n` nested
    /// `<=>` has an NNF of about `2^n` nodes.  The conversion shares them, so
    /// memory stays linear in the size of the formula, but every function that walks an [`Nnf`] visits
    /// each node once per path to it, and distribution multiplies further:
    /// past this size the conversions from an [`Nnf`] return [`TooLarge`]
    /// rather than run for ever.  Sizes are counted before anything is built.
    /// Simplifying a DNF or a CNF can still take time quadratic in its number
    /// of sets, and [`Dnf::from_truth_table`](crate::normal_form::Dnf::from_truth_table),
    /// bounded by its cells, evaluates the formula once per row, each time
    /// visiting a shared node once per path to it.
    pub const MAX_SIZE: usize = 1 << 20;

    /// The NNF of the negation of `formula`, without building `~formula`.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when the result would have more than
    /// [`Nnf::MAX_SIZE`] nodes.
    pub fn negation_of(formula: &PropFormula) -> Result<Self, TooLarge> {
        if sizes(formula).1 > Self::MAX_SIZE {
            return Err(TooLarge);
        }
        Ok(Rc::unwrap_or_clone(both(formula).1))
    }

    /// The truth value of the formula under `valuation`.
    ///
    /// `None` when the evaluation needs an atom `valuation` has no value for;
    /// `/\` and `\/` stop at their left operand when it decides.
    #[must_use]
    pub fn eval(&self, valuation: &Valuation) -> Option<bool> {
        Some(match self {
            Self::Literal(literal) => literal.eval(valuation)?,
            Self::And(lhs, rhs) => lhs.eval(valuation)? && rhs.eval(valuation)?,
            Self::Or(lhs, rhs) => lhs.eval(valuation)? || rhs.eval(valuation)?,
        })
    }

    /// Builds `lhs /\ rhs`, sharing its operands.
    fn and(lhs: &Rc<Self>, rhs: &Rc<Self>) -> Rc<Self> {
        Rc::new(Self::And(Rc::clone(lhs), Rc::clone(rhs)))
    }

    /// Builds `lhs \/ rhs`, sharing its operands.
    fn or(lhs: &Rc<Self>, rhs: &Rc<Self>) -> Rc<Self> {
        Rc::new(Self::Or(Rc::clone(lhs), Rc::clone(rhs)))
    }
}

impl TryFrom<&PropFormula> for Nnf {
    type Error = TooLarge;

    /// The NNF of `formula`.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when the result would have more than
    /// [`Nnf::MAX_SIZE`] nodes.
    fn try_from(formula: &PropFormula) -> Result<Self, TooLarge> {
        if sizes(formula).0 > Self::MAX_SIZE {
            return Err(TooLarge);
        }
        Ok(Rc::unwrap_or_clone(both(formula).0))
    }
}

// snippet: Conversion
/// The NNF of `formula` and the NNF of `~formula`, together: each occurrence
/// of a subformula is converted once, and the two results share the
/// conversions of the operands.
fn both(formula: &PropFormula) -> (Rc<Nnf>, Rc<Nnf>) {
    match formula {
        PropFormula::Atom { name } => {
            let shared: Rc<str> = Rc::from(name.as_str());
            (
                Rc::new(Nnf::Literal(positive(Rc::clone(&shared)))),
                Rc::new(Nnf::Literal(negative(shared))),
            )
        }
        PropFormula::Not { formula: negated } => {
            let (pos, neg) = both(negated);
            (neg, pos)
        }
        PropFormula::And { lhs, rhs } => {
            let ((lhs_pos, lhs_neg), (rhs_pos, rhs_neg)) = (both(lhs), both(rhs));
            (Nnf::and(&lhs_pos, &rhs_pos), Nnf::or(&lhs_neg, &rhs_neg))
        }
        PropFormula::Or { lhs, rhs } => {
            let ((lhs_pos, lhs_neg), (rhs_pos, rhs_neg)) = (both(lhs), both(rhs));
            (Nnf::or(&lhs_pos, &rhs_pos), Nnf::and(&lhs_neg, &rhs_neg))
        }
        PropFormula::Implies { lhs, rhs } => {
            let ((lhs_pos, lhs_neg), (rhs_pos, rhs_neg)) = (both(lhs), both(rhs));
            (Nnf::or(&lhs_neg, &rhs_pos), Nnf::and(&lhs_pos, &rhs_neg))
        }
        PropFormula::Iff { lhs, rhs } => {
            let ((lhs_pos, lhs_neg), (rhs_pos, rhs_neg)) = (both(lhs), both(rhs));
            (
                Nnf::or(&Nnf::and(&lhs_pos, &rhs_pos), &Nnf::and(&lhs_neg, &rhs_neg)),
                Nnf::or(&Nnf::and(&lhs_pos, &rhs_neg), &Nnf::and(&lhs_neg, &rhs_pos)),
            )
        }
    }
}
// end snippet

/// The number of nodes of the two NNFs [`both`] gives for `formula`,
/// counted as trees, computed without building them, saturating at
/// `usize::MAX`.
///
/// It follows [`both`] rule by rule, in time linear in the number of
/// distinct nodes of `formula`: a shared subformula is visited once.
fn sizes(formula: &PropFormula) -> (usize, usize) {
    sizes_in(formula, &mut Shared::new())
}

/// The sizes of [`sizes`], with those of the shared subformulas met so far.
fn sizes_in(formula: &PropFormula, shared: &mut Shared<(usize, usize)>) -> (usize, usize) {
    /// The size of a binary node over operands of sizes `lhs` and `rhs`.
    const fn node(lhs: usize, rhs: usize) -> usize {
        lhs.saturating_add(rhs).saturating_add(1)
    }
    let mut operand = |part: &Rc<PropFormula>| shared.visit(part, sizes_in);
    match formula {
        PropFormula::Atom { .. } => (1, 1),
        PropFormula::Not { formula: negated } => {
            let (pos, neg) = operand(negated);
            (neg, pos)
        }
        PropFormula::And { lhs, rhs } | PropFormula::Or { lhs, rhs } => {
            let ((lhs_pos, lhs_neg), (rhs_pos, rhs_neg)) = (operand(lhs), operand(rhs));
            (node(lhs_pos, rhs_pos), node(lhs_neg, rhs_neg))
        }
        PropFormula::Implies { lhs, rhs } => {
            let ((lhs_pos, lhs_neg), (rhs_pos, rhs_neg)) = (operand(lhs), operand(rhs));
            (node(lhs_neg, rhs_pos), node(lhs_pos, rhs_neg))
        }
        PropFormula::Iff { lhs, rhs } => {
            let ((lhs_pos, lhs_neg), (rhs_pos, rhs_neg)) = (operand(lhs), operand(rhs));
            (
                node(node(lhs_pos, rhs_pos), node(lhs_neg, rhs_neg)),
                node(node(lhs_pos, rhs_neg), node(lhs_neg, rhs_pos)),
            )
        }
    }
}

impl fmt::Display for Nnf {
    /// Prints in the concrete syntax of [`PropFormula`], with the parentheses
    /// its parser needs: `/\` binds tighter than `\/`, both fold to the left.
    /// An NNF can be higher than [`PropFormula::MAX_HEIGHT`], and then its
    /// text does not parse back: the parser returns `TooDeep`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// Prints `operand`, parenthesised when `needs` says so.
        fn operand(f: &mut fmt::Formatter<'_>, operand: &Nnf, needs: bool) -> fmt::Result {
            if needs {
                write!(f, "({operand})")
            } else {
                write!(f, "{operand}")
            }
        }
        match self {
            Self::Literal(literal) => write!(f, "{literal}"),
            Self::And(lhs, rhs) => {
                operand(f, lhs, matches!(**lhs, Self::Or(..)))?;
                f.write_str(" /\\ ")?;
                operand(f, rhs, !matches!(**rhs, Self::Literal(_)))
            }
            Self::Or(lhs, rhs) => {
                operand(f, lhs, false)?;
                f.write_str(" \\/ ")?;
                operand(f, rhs, matches!(**rhs, Self::Or(..)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{positive, sizes, Literal, Nnf, TooLarge};
    use crate::syntax::PropFormula as F;

    /// The NNF of `text`, printed.
    fn nnf(text: &str) -> String {
        Nnf::try_from(&text.parse::<F>().unwrap())
            .unwrap()
            .to_string()
    }

    #[test]
    fn each_rule_pushes_negation_inwards() {
        assert_eq!(nnf("p => q"), r"~p \/ q");
        assert_eq!(nnf("p <=> q"), r"p /\ q \/ ~p /\ ~q");
        assert_eq!(nnf("~(p => q)"), r"p /\ ~q");
        assert_eq!(nnf("~(p <=> q)"), r"p /\ ~q \/ ~p /\ q");
        assert_eq!(nnf("~~p"), "p");
        assert_eq!(nnf(r"~(p /\ q)"), r"~p \/ ~q");
        assert_eq!(nnf(r"~(p \/ q)"), r"~p /\ ~q");
    }

    #[test]
    fn peirces_law_keeps_only_the_parentheses_the_parser_needs() {
        // ((~p \/ q) /\ ~p) \/ p, with only the parentheses the parser needs.
        assert_eq!(nnf("((p => q) => p) => p"), r"(~p \/ q) /\ ~p \/ p");
    }

    #[test]
    fn printing_keeps_the_grouping() {
        assert_eq!(nnf(r"p /\ (q /\ r)"), r"p /\ (q /\ r)");
        assert_eq!(nnf(r"p \/ (q \/ r)"), r"p \/ (q \/ r)");
        assert_eq!(nnf(r"(p \/ q) /\ r"), r"(p \/ q) /\ r");
        assert_eq!(nnf(r"p /\ q \/ r"), r"p /\ q \/ r");
    }

    /// The number of nodes of `nnf`, by walking it.
    fn nodes(nnf: &Nnf) -> usize {
        match nnf {
            Nnf::Literal(_) => 1,
            Nnf::And(lhs, rhs) | Nnf::Or(lhs, rhs) => {
                nodes(lhs).saturating_add(nodes(rhs)).saturating_add(1)
            }
        }
    }

    #[test]
    fn sizes_count_the_nodes_built() {
        for text in ["p", "~(p => q)", "(p <=> q) <=> ~r", r"~(p /\ (q \/ ~r))"] {
            let formula: F = text.parse().unwrap();
            let (pos, neg) = sizes(&formula);
            let positive = Nnf::try_from(&formula).unwrap();
            let negative = Nnf::negation_of(&formula).unwrap();
            assert_eq!(pos, nodes(&positive), "{text}");
            assert_eq!(neg, nodes(&negative), "{text}");
        }
    }

    /// The copies of the `<=>` rules: 40 nested `<=>` would make an NNF of
    /// about `2^40` nodes, refused before any is built.
    #[test]
    fn a_chain_of_equivalences_is_too_large() {
        let chain = vec!["p"; 41].join(" <=> ").parse::<F>().unwrap();
        assert_eq!(Nnf::try_from(&chain), Err(TooLarge));
        assert_eq!(Nnf::negation_of(&chain), Err(TooLarge));
    }

    /// `p` doubled 64 times: about 128 nodes and 2^64 paths, sized without
    /// walking them.
    #[test]
    fn a_shared_subformula_is_sized_once() {
        let doubled = (0..64).fold(F::atom("p"), |half, _: usize| F::and(half.clone(), half));
        assert_eq!(sizes(&doubled), (usize::MAX, usize::MAX));
        assert_eq!(Nnf::try_from(&doubled), Err(TooLarge));
    }

    #[test]
    fn the_opposite_of_the_opposite_is_the_literal() {
        let literal: Literal = positive("p".into());
        assert_eq!(literal.opposite().to_string(), "~p");
        assert_eq!(literal.opposite().opposite(), literal);
    }
}
