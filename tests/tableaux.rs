//! The tableaux against the truth table and the normal forms.
#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test file is a test crate of its own"
)]

use proptest::prelude::{proptest, Strategy};
use proptest::sample::select;

use prop::logic::{ProofStatus, Prover, SatStatus};
use prop::normal_form::{Dnf, TooLarge};
use prop::syntax::PropFormula as F;
use prop::tableaux::{Tableaux, ThroughDnf};
use prop::truth_table::TruthTable;
use rstest::rstest;
use rstest_reuse::apply;

mod common;
use common::{props, Prop, Status};

/// Generates a formula over `p`, `q`, `r` and `s`.
fn formula() -> impl Strategy<Value = F> {
    common::formula(select(&["p", "q", "r", "s"][..]).prop_map(F::atom).boxed())
}

/// The status `prover` gives `formula`, after checking its evidence: a model
/// makes the formula true, a counterexample false.
fn status<P>(formula: &F, prover: &mut P) -> Status
where
    P: Prover,
{
    let sat = prover.sat();
    let proof = prover.prove();
    if let SatStatus::Sat(model) = &sat {
        assert_eq!(formula.eval(model), Some(true), "model of {formula}");
    }
    if let ProofStatus::Countered(counterexample) = &proof {
        assert_eq!(
            formula.eval(counterexample),
            Some(false),
            "counterexample to {formula}"
        );
    }
    match (sat, proof) {
        (SatStatus::Sat(_), ProofStatus::Proved) => Status::Valid,
        (SatStatus::Sat(_), ProofStatus::Countered(_)) => Status::Contingent,
        (SatStatus::Unsat, ProofStatus::Countered(_)) => Status::Unsat,
        (sat_status, proof_status) => {
            panic!("{sat_status:?} and {proof_status:?} contradict each other for {formula}")
        }
    }
}

// snippet: Tableaux on the set
/// The tableaux agree with the status of every proposition of the set.
#[apply(props)]
fn the_tableaux_confirm_the_status(#[case] prop: Prop) {
    let formula = prop.text().parse::<F>().expect("unexpected parse failure");
    let mut tableaux = Tableaux::new(formula.clone());
    assert_eq!(
        status(&formula, &mut tableaux),
        prop.status(),
        "{}",
        prop.text()
    );
}
// end snippet

proptest! {
    // snippet: Tableaux against the truth table
    /// The tableaux and the truth table agree, with evidence that checks out.
    #[test]
    fn the_tableaux_agree_with_the_truth_table(formula in formula()) {
        let by_tableaux = status(&formula, &mut Tableaux::new(formula.clone()));
        let by_table = status(&formula, &mut TruthTable::new(formula.clone()));
        proptest::prop_assert_eq!(by_tableaux, by_table);
    }
    // end snippet

    /// A formula has an open branch exactly when its simplified DNF has a
    /// conjunction left.
    #[test]
    fn the_tableaux_and_the_simplified_dnf_agree(formula in formula()) {
        if let Ok(dnf) = Dnf::try_from(&formula) {
            let open = matches!(Tableaux::new(formula).sat(), SatStatus::Sat(_));
            proptest::prop_assert_eq!(open, !dnf.conjunctions().is_empty());
        }
    }
}

/// The slow tableaux agree with the status of every proposition of the set.
#[apply(props)]
fn the_slow_tableaux_confirm_the_status(#[case] prop: Prop) {
    let formula = prop.text().parse::<F>().expect("unexpected parse failure");
    let mut slow = ThroughDnf::try_new(formula.clone()).unwrap();
    assert_eq!(
        status(&formula, &mut slow),
        prop.status(),
        "{}",
        prop.text()
    );
}

proptest! {
    /// Both implementations give the same answers, when the DNF fits.
    #[test]
    fn both_implementations_agree(formula in formula()) {
        if let Ok(mut slow) = ThroughDnf::try_new(formula.clone()) {
            let by_dnf = status(&formula, &mut slow);
            let lazily = status(&formula, &mut Tableaux::new(formula.clone()));
            proptest::prop_assert_eq!(by_dnf, lazily);
        }
    }
}

// snippet: The cost of the two implementations
/// `n` disjunctions of two atoms, `(q0 \/ r0) /\ ... /\ (q<n-1> \/ r<n-1>)`:
/// a tableau of `2^n` branches.
fn pairs(count: usize) -> String {
    let pairs: Vec<String> = (0..count)
        .map(|index| format!(r"(q{index} \/ r{index})"))
        .collect();
    pairs.join(r" /\ ")
}

/// The work each implementation does to answer both questions: the
/// expansions of the lazy tableau, the branches built through the DNF.
fn work(text: &str) -> (usize, usize) {
    let formula = text.parse::<F>().expect("unexpected parse failure");
    let mut lazy = Tableaux::new(formula.clone());
    let mut slow = ThroughDnf::try_new(formula).unwrap();
    let _sat = (lazy.sat(), slow.sat());
    let _proof = (lazy.prove(), slow.prove());
    (lazy.expansions(), slow.branches())
}

/// A contradiction above `n` disjunctions: the lazy tableau puts `p` and `~p`
/// on its first branch before any split, and closes it (`sat`, 1 expansion);
/// `prove` splits the negation once per conjunction, `n + 1` times, and its
/// leftmost side is open, a counterexample (`n + 2` expansions, the root and
/// the left side of each split).  Through the DNF, all `2^n` branches of the
/// formula are built before the first is closed, plus the `n + 2` of the
/// negation.
#[rstest]
#[case::one(1, 4, 5)]
#[case::four(4, 7, 22)]
#[case::eight(8, 11, 266)]
#[case::twelve(12, 15, 4_110)]
fn an_early_contradiction_closes_every_branch_at_once(
    #[case] count: usize,
    #[case] lazy: usize,
    #[case] slow: usize,
) {
    assert_eq!(work(&format!(r"p /\ ~p /\ {}", pairs(count))), (lazy, slow));
}

/// A satisfiable formula: the lazy tableau splits once per disjunction and
/// stops at its first open branch (`n + 1` expansions), then splits the
/// negation `n - 1` times before an open side, a counterexample (`n` more).
/// Through the DNF, every branch is built first: `2^n` for the formula, `n`
/// for its negation.
#[rstest]
#[case::one(1, 3, 3)]
#[case::four(4, 9, 20)]
#[case::eight(8, 17, 264)]
#[case::twelve(12, 25, 4_108)]
fn the_first_open_branch_ends_the_search(
    #[case] count: usize,
    #[case] lazy: usize,
    #[case] slow: usize,
) {
    assert_eq!(work(&pairs(count)), (lazy, slow));
}

/// At 16 disjunctions under the contradiction, the DNF would hold more than
/// a million literals and is refused; the lazy tableau answers after 19
/// expansions.
#[test]
fn past_the_size_limit_only_the_lazy_tableau_answers() {
    let formula = format!(r"p /\ ~p /\ {}", pairs(16)).parse::<F>().unwrap();
    assert!(matches!(
        ThroughDnf::try_new(formula.clone()),
        Err(TooLarge { .. })
    ));
    let mut lazy = Tableaux::new(formula);
    assert_eq!(lazy.sat(), SatStatus::Unsat);
    assert!(matches!(lazy.prove(), ProofStatus::Countered(_)));
    assert_eq!(lazy.expansions(), 19);
}
// end snippet
