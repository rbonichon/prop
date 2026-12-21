use std::sync::atomic::{AtomicUsize, Ordering};

/// Name of a propositional variable.
pub type Var = String;

/// Prefix of the names [`PropFormula::fresh_atom`] makes.
const FRESH_ATOM_PREFIX: &str = "_g";

// snippet: Formula
/// Representation for propositional logic formulas.
///
/// Every variant is `#[non_exhaustive]` (RFC 2008): outside this crate a
/// formula can be matched on but not built by naming a variant, so the
/// constructors below are the only way in — the Rust counterpart of an OCaml
/// `private` type.  The enum itself is left exhaustive, so external matches
/// still get the four cases checked.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PropFormula {
    /// A propositional variable.
    #[non_exhaustive]
    Atom { name: Var },
    /// Logical negation.
    #[non_exhaustive]
    Not { formula: Box<PropFormula> },
    /// Logical conjunction (AND).
    #[non_exhaustive]
    And {
        lhs: Box<PropFormula>,
        rhs: Box<PropFormula>,
    },
    /// Logical disjunction (OR).
    #[non_exhaustive]
    Or {
        lhs: Box<PropFormula>,
        rhs: Box<PropFormula>,
    },
}
// end snippet

impl PropFormula {
    /// Creates an atomic formula from a name.
    pub fn atom(name: &str) -> Self {
        Self::Atom {
            name: name.to_string(),
        }
    }

    /// Creates a fresh atom: each call returns an atom no earlier call returned.
    ///
    /// Names are `_g0`, `_g1`, … drawn from a process-wide counter, so they are
    /// distinct across threads too.  They are valid identifiers, which keeps
    /// printing and parsing inverse; the price is that a formula whose own
    /// atoms start with `_g` may share a name with a generated one.
    pub fn fresh_atom() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        Self::Atom {
            name: format!("{FRESH_ATOM_PREFIX}{n}"),
        }
    }

    /// Creates a negated formula.
    pub fn not(formula: Self) -> Self {
        Self::Not {
            formula: Box::new(formula),
        }
    }

    /// Creates a conjunctive formula.
    pub fn and(lhs: Self, rhs: Self) -> Self {
        Self::And {
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    /// Creates a disjunctive formula.
    pub fn or(lhs: Self, rhs: Self) -> Self {
        Self::Or {
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    // snippet: Derived connectives
    /// Creates an implication formula.
    /// p => q is an alias to ~p \/ q.
    pub fn implies(lhs: Self, rhs: Self) -> Self {
        Self::or(Self::not(lhs), rhs)
    }

    /// Creates an iff formula.
    /// p <=> q is an alias to (p => q) /\ (q => p)
    pub fn iff(lhs: Self, rhs: Self) -> Self {
        let imp0 = Self::implies(lhs.clone(), rhs.clone());
        let imp1 = Self::implies(rhs, lhs);
        Self::and(imp0, imp1)
    }
    // end snippet
}

#[cfg(test)]
mod tests {
    use super::PropFormula as F;

    #[test]
    fn fresh_atom_differs_on_each_call() {
        let a = F::fresh_atom();
        let b = F::fresh_atom();
        assert_ne!(a, b);
        assert!(matches!(a, F::Atom { .. }));
    }

    #[test]
    fn fresh_atom_round_trips() {
        let a = F::fresh_atom();
        assert_eq!(a.to_string().parse::<F>().unwrap(), a);
    }
}
