//! Normal forms: the negation normal form, and the disjunctive and
//! conjunctive normal forms built from it.
//!
//! [`Nnf`] pushes negation down to the atoms.  [`Dnf`] and [`Cnf`] are sets
//! of sets of [`Literal`]s, as in Harrison's Handbook.  Every conversion
//! refuses a result larger than [`Nnf::MAX_SIZE`], returning [`TooLarge`].

use core::error::Error;
use core::fmt;

/// DNF and CNF, from the truth table and by distribution.
mod dnf;
/// Negation normal form and literals.
mod nnf;

pub(crate) use dnf::complementary;
pub use dnf::{Cnf, Dnf};
pub use nnf::{Literal, Nnf};

/// Error of a normal form that would be larger than [`Nnf::MAX_SIZE`]: nodes
/// of an NNF, literals of a DNF or CNF, or cells of a truth table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TooLarge;

impl fmt::Display for TooLarge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "normal form larger than {} nodes, literals or cells",
            Nnf::MAX_SIZE
        )
    }
}

impl Error for TooLarge {}
