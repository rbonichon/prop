//! A generator of formulas, for the property tests.

use proptest::prelude::{prop_oneof, BoxedStrategy, Strategy};

use prop::syntax::PropFormula as F;

// snippet: Formula generator
/// Generates a formula over the atoms `atom` generates, built through the
/// public constructors, every one of them included.
pub(crate) fn formula(atom: BoxedStrategy<F>) -> impl Strategy<Value = F> {
    atom.prop_recursive(10, 48, 10, |inner| {
        prop_oneof![
            inner.clone().prop_map(F::not),
            (inner.clone(), inner.clone()).prop_map(|(lhs, rhs)| F::and(lhs, rhs)),
            (inner.clone(), inner.clone()).prop_map(|(lhs, rhs)| F::or(lhs, rhs)),
            (inner.clone(), inner.clone()).prop_map(|(lhs, rhs)| F::implies(lhs, rhs)),
            (inner.clone(), inner).prop_map(|(lhs, rhs)| F::iff(lhs, rhs)),
        ]
    })
}
// end snippet
