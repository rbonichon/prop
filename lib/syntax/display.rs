//! Printing: from abstract syntax back to concrete syntax.

use std::fmt;

use crate::syntax::PropFormula;

/// Binding powers of the concrete syntax, mirroring the productions of the
/// parser: `\/` < `/\` < `~` < atom.  The derived connectives `=>` and `<=>`
/// have no counterpart here since the constructors desugar them away.
const PREC_OR: u8 = 1;
const PREC_AND: u8 = 2;
const PREC_NOT: u8 = 3;
const PREC_ATOM: u8 = 4;

// snippet: impl Display
impl fmt::Display for PropFormula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Atom { name } => f.write_str(name),
            Self::Not { formula } => {
                f.write_str("~")?;
                operand(f, formula, PREC_NOT)
            }
            Self::And { lhs, rhs } => binary(f, "/\\", PREC_AND, lhs, rhs),
            Self::Or { lhs, rhs } => binary(f, "\\/", PREC_OR, lhs, rhs),
        }
    }
}
// end snippet

fn precedence(formula: &PropFormula) -> u8 {
    match formula {
        PropFormula::Atom { .. } => PREC_ATOM,
        PropFormula::Not { .. } => PREC_NOT,
        PropFormula::And { .. } => PREC_AND,
        PropFormula::Or { .. } => PREC_OR,
    }
}

/// Prints `lhs op rhs`, where `op` binds with power `prec`.
fn binary(
    f: &mut fmt::Formatter<'_>,
    op: &str,
    prec: u8,
    lhs: &PropFormula,
    rhs: &PropFormula,
) -> fmt::Result {
    operand(f, lhs, prec)?;
    write!(f, " {op} ")?;
    // The parser folds equal binding powers to the left, so a right operand of
    // the same power needs the parentheses its left twin can do without.
    operand(f, rhs, prec + 1)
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

#[cfg(test)]
mod tests {
    use crate::syntax::{PropFormula as F, Var};

    /// `N` distinct fresh atoms, each paired with its name.  The expected
    /// strings are built from the names taken out of the atoms, not from their
    /// `Display`, so the atom case is not checked against itself.
    fn atoms<const N: usize>() -> [(F, Var); N] {
        std::array::from_fn(|_| {
            let atom = F::fresh_atom();
            let F::Atom { name } = &atom else {
                unreachable!("fresh_atom returns an atom")
            };
            let name = name.clone();
            (atom, name)
        })
    }

    #[test]
    fn core_connectives() {
        let [(p, np), (q, nq)] = atoms();
        assert_eq!(p.to_string(), np);
        assert_eq!(F::not(p.clone()).to_string(), format!("~{np}"));
        assert_eq!(
            F::and(p.clone(), q.clone()).to_string(),
            format!("{np} /\\ {nq}")
        );
        assert_eq!(F::or(p, q).to_string(), format!("{np} \\/ {nq}"));
    }

    #[test]
    fn precedence_saves_parentheses() {
        let [(p, np), (q, nq), (r, nr)] = atoms();
        let f = F::or(F::and(F::not(p), q), r);
        assert_eq!(f.to_string(), format!("~{np} /\\ {nq} \\/ {nr}"));
    }

    #[test]
    fn loosely_binding_operands_are_parenthesised() {
        let [(p, np), (q, nq), (r, nr)] = atoms();
        let f = F::not(F::or(p.clone(), q.clone()));
        assert_eq!(f.to_string(), format!("~({np} \\/ {nq})"));

        let f = F::and(p, F::or(q, r));
        assert_eq!(f.to_string(), format!("{np} /\\ ({nq} \\/ {nr})"));
    }

    #[test]
    fn right_nesting_is_parenthesised() {
        let [(p, np), (q, nq), (r, nr)] = atoms();
        let f = F::and(p.clone(), F::and(q.clone(), r.clone()));
        assert_eq!(f.to_string(), format!("{np} /\\ ({nq} /\\ {nr})"));

        let f = F::and(F::and(p, q), r);
        assert_eq!(f.to_string(), format!("{np} /\\ {nq} /\\ {nr}"));
    }

    #[test]
    fn repeated_negation_needs_no_parentheses() {
        let [(p, np)] = atoms();
        assert_eq!(F::not(F::not(p)).to_string(), format!("~~{np}"));
    }
}
