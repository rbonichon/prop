//! Printing: from abstract syntax back to concrete syntax.

use core::fmt;

use crate::syntax::PropFormula;

// Binding powers of the concrete syntax, mirroring the productions of the
// parser: `<=>` < `=>` < `\/` < `/\` < `~` < atom.
/// Binding power of `<=>`.
const PREC_IFF: u8 = 1;
/// Binding power of `=>`.
const PREC_IMPLIES: u8 = 2;
/// Binding power of `\/`.
const PREC_OR: u8 = 3;
/// Binding power of `/\`.
const PREC_AND: u8 = 4;
/// Binding power of `~`.
const PREC_NOT: u8 = 5;
/// Binding power of an atom: nothing binds tighter.
const PREC_ATOM: u8 = 6;

/// How the parser groups a chain of one binary connective.
#[derive(Debug, Clone, Copy)]
enum Assoc {
    /// `p op q op r` is `(p op q) op r`.
    Left,
    /// `p op q op r` is `p op (q op r)`.
    Right,
}

// snippet: impl Display
impl fmt::Display for PropFormula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Atom { name } => f.write_str(name),
            Self::Not { formula } => {
                f.write_str("~")?;
                operand(f, formula, PREC_NOT)
            }
            Self::And { lhs, rhs } => binary(f, "/\\", PREC_AND, Assoc::Left, lhs, rhs),
            Self::Or { lhs, rhs } => binary(f, "\\/", PREC_OR, Assoc::Left, lhs, rhs),
            Self::Implies { lhs, rhs } => binary(f, "=>", PREC_IMPLIES, Assoc::Right, lhs, rhs),
            Self::Iff { lhs, rhs } => binary(f, "<=>", PREC_IFF, Assoc::Left, lhs, rhs),
        }
    }
}
// end snippet

// snippet: Parenthesising
/// Binding power of the connective at the root of `formula`.
const fn precedence(formula: &PropFormula) -> u8 {
    match formula {
        PropFormula::Atom { .. } => PREC_ATOM,
        PropFormula::Not { .. } => PREC_NOT,
        PropFormula::And { .. } => PREC_AND,
        PropFormula::Or { .. } => PREC_OR,
        PropFormula::Implies { .. } => PREC_IMPLIES,
        PropFormula::Iff { .. } => PREC_IFF,
    }
}

/// Prints `lhs op rhs`, where `op` binds with power `prec` and groups as
/// `assoc` says.
fn binary(
    f: &mut fmt::Formatter<'_>,
    op: &str,
    prec: u8,
    assoc: Assoc,
    lhs: &PropFormula,
    rhs: &PropFormula,
) -> fmt::Result {
    // An operand of the same power as `op` needs parentheses on the side the
    // parser does not group: the right one for a connective folded to the
    // left, the left one for `=>`, which nests to the right.
    let tighter = prec.saturating_add(1);
    let (lhs_min, rhs_min) = match assoc {
        Assoc::Left => (prec, tighter),
        Assoc::Right => (tighter, prec),
    };
    operand(f, lhs, lhs_min)?;
    write!(f, " {op} ")?;
    operand(f, rhs, rhs_min)
}

/// Prints `formula` in a position that binds with power `min`, parenthesising
/// it when it binds more loosely — exactly when omitting the parentheses would
/// make the printed form parse back to a different tree.
fn operand(f: &mut fmt::Formatter<'_>, formula: &PropFormula, min: u8) -> fmt::Result {
    if precedence(formula) < min {
        write!(f, "({formula})")
    } else {
        write!(f, "{formula}")
    }
}
// end snippet

#[cfg(test)]
mod tests {
    use crate::syntax::PropFormula as F;

    #[test]
    fn core_connectives() {
        let [p, q] = ["p", "q"].map(F::atom);
        assert_eq!(p.to_string(), "p");
        assert_eq!(F::not(p.clone()).to_string(), "~p");
        assert_eq!(F::and(p.clone(), q.clone()).to_string(), r"p /\ q");
        assert_eq!(F::or(p, q).to_string(), r"p \/ q");
    }

    #[test]
    fn precedence_saves_parentheses() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        let f = F::or(F::and(F::not(p), q), r);
        assert_eq!(f.to_string(), r"~p /\ q \/ r");
    }

    #[test]
    fn loosely_binding_operands_are_parenthesised() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        let negated = F::not(F::or(p.clone(), q.clone()));
        assert_eq!(negated.to_string(), r"~(p \/ q)");

        let conjoined = F::and(p, F::or(q, r));
        assert_eq!(conjoined.to_string(), r"p /\ (q \/ r)");
    }

    #[test]
    fn right_nesting_is_parenthesised() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        let right = F::and(p.clone(), F::and(q.clone(), r.clone()));
        assert_eq!(right.to_string(), r"p /\ (q /\ r)");

        let left = F::and(F::and(p, q), r);
        assert_eq!(left.to_string(), r"p /\ q /\ r");
    }

    #[test]
    fn implication_nests_to_the_right() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        let right = F::implies(p.clone(), F::implies(q.clone(), r.clone()));
        assert_eq!(right.to_string(), "p => q => r");

        let left = F::implies(F::implies(p, q), r);
        assert_eq!(left.to_string(), "(p => q) => r");
    }

    #[test]
    fn equivalence_binds_loosest_and_folds_to_the_left() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        let left = F::iff(F::iff(p.clone(), q.clone()), r.clone());
        assert_eq!(left.to_string(), "p <=> q <=> r");

        let right = F::iff(p.clone(), F::iff(q.clone(), r.clone()));
        assert_eq!(right.to_string(), "p <=> (q <=> r)");

        let mixed = F::iff(
            F::implies(p.clone(), F::or(q.clone(), r.clone())),
            p.clone(),
        );
        assert_eq!(mixed.to_string(), r"p => q \/ r <=> p");

        let inside = F::and(F::implies(p, q.clone()), F::not(F::iff(q, r)));
        assert_eq!(inside.to_string(), r"(p => q) /\ ~(q <=> r)");
    }

    #[test]
    fn repeated_negation_needs_no_parentheses() {
        assert_eq!(F::not(F::not(F::atom("p"))).to_string(), "~~p");
    }
}
