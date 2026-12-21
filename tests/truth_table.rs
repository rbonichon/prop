//! The truth-table checkers and the [`TruthTable`] prover, against each other
//! and the proposition set.
#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test file is a test crate of its own"
)]

use proptest::prelude::{any, proptest, Strategy};
use proptest::sample::select;

use prop::logic::{ProofStatus, Prover as _, SatStatus};
use prop::semantics::valuations;
use prop::syntax::PropFormula as F;
use prop::truth_table::{counterexample, is_satisfiable, is_tautology, TruthTable};
use rstest::rstest;
use rstest_reuse::apply;

mod common;
use common::{props, Prop, Status};

/// Generates a formula over `p`, `q`, `r` and `s`: at most 16 rows.
fn formula() -> impl Strategy<Value = F> {
    common::formula(select(&["p", "q", "r", "s"][..]).prop_map(F::atom).boxed())
}

proptest! {
    // snippet: Tautology and satisfiability
    /// A formula is a tautology exactly when its negation is unsatisfiable.
    #[test]
    fn tautology_is_unsatisfiable_negation(formula in formula()) {
        let tautology = is_tautology(&formula);
        proptest::prop_assert_eq!(tautology, !is_satisfiable(&F::not(formula)));
    }
    // end snippet

    /// The prover and the checkers agree on the witnesses, whichever
    /// question comes first: the first row, in truth-table order, that
    /// answers it.
    #[test]
    fn the_prover_finds_the_first_witnesses(formula in formula(), sat_first in any::<bool>()) {
        let mut table = TruthTable::new(formula.clone());
        let answers = if sat_first {
            let sat_status = table.sat();
            (sat_status, table.prove())
        } else {
            let proof_status = table.prove();
            (table.sat(), proof_status)
        };
        let first_model = valuations(&formula.atoms()).find(|row| formula.eval(row) == Some(true));
        let expected = (
            first_model.map_or(SatStatus::Unsat, SatStatus::Sat),
            counterexample(&formula).map_or(ProofStatus::Proved, ProofStatus::Countered),
        );
        proptest::prop_assert_eq!(answers, expected);
    }
}

// snippet: Status check
/// The truth table agrees with the status of every proposition of the set.
#[apply(props)]
fn the_truth_table_confirms_the_status(#[case] prop: Prop) {
    let formula = prop.text().parse::<F>().expect("unexpected parse failure");
    let status = match (is_tautology(&formula), is_satisfiable(&formula)) {
        (true, _) => Status::Valid,
        (false, true) => Status::Contingent,
        (false, false) => Status::Unsat,
    };
    assert_eq!(status, prop.status(), "{}", prop.text());
}
// end snippet

/// The [`TruthTable`] prover agrees with the status of every proposition of
/// the set, and gives evidence that checks out.
#[apply(props)]
fn the_truth_table_prover_confirms_the_status(#[case] prop: Prop) {
    let formula = prop.text().parse::<F>().expect("unexpected parse failure");
    let mut table = TruthTable::new(formula.clone());
    let status = match (table.sat(), table.prove()) {
        (SatStatus::Sat(model), ProofStatus::Proved) => {
            assert_eq!(formula.eval(&model), Some(true));
            Status::Valid
        }
        (SatStatus::Sat(model), ProofStatus::Countered(counterexample)) => {
            assert_eq!(formula.eval(&model), Some(true));
            assert_eq!(formula.eval(&counterexample), Some(false));
            Status::Contingent
        }
        (SatStatus::Unsat, ProofStatus::Countered(counterexample)) => {
            assert_eq!(formula.eval(&counterexample), Some(false));
            Status::Unsat
        }
        (sat, proof) => panic!("{sat:?} and {proof:?} contradict each other"),
    };
    assert_eq!(status, prop.status(), "{}", prop.text());
}
