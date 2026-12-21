use alloc::collections::BTreeMap;
use alloc::rc::Rc;

use crate::syntax::PropFormula;

/// The results of a walk over a formula, kept for its shared subformulas, so
/// that the walk visits each node once however many paths lead to it.
///
/// Operands are [`Rc`]s, so in `F::and(f.clone(), f)` the two operands are
/// shallow copies of `f` that share its operands: `n` such doublings make
/// about `2n` nodes but `2^n` paths.
///
/// One `Shared` serves one walk of one borrowed formula: reused for another,
/// a freed node's address could match a stale result.
#[derive(Debug)]
pub(crate) struct Shared<T> {
    /// The result for each shared node met so far, by address.
    known: BTreeMap<usize, T>,
}

impl<T> Shared<T>
where
    T: Copy,
{
    /// No result known yet.
    pub(crate) const fn new() -> Self {
        Self {
            known: BTreeMap::new(),
        }
    }

    /// The result of `walk` on `operand`, computed once per shared node.
    ///
    /// A node with a single owner has a single parent, itself visited once,
    /// so only nodes with several owners are remembered: a formula without
    /// sharing allocates nothing.  Addresses identify nodes because the
    /// formula walked, borrowed for the walk, keeps them all alive.
    pub(crate) fn visit<W>(&mut self, operand: &Rc<PropFormula>, walk: W) -> T
    where
        W: FnOnce(&PropFormula, &mut Self) -> T,
    {
        if Rc::strong_count(operand) == 1 {
            return walk(operand, self);
        }
        let address = Rc::as_ptr(operand).addr();
        if let Some(&known) = self.known.get(&address) {
            return known;
        }
        let result = walk(operand, self);
        let _previous = self.known.insert(address, result);
        result
    }
}
