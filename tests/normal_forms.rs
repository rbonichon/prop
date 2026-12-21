//! The normal forms against the truth table.
#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test file is a test crate of its own"
)]

use proptest::prelude::{proptest, Strategy};
use proptest::sample::select;

use prop::normal_form::Nnf;
use prop::normal_form::{Cnf, Dnf};
use prop::semantics::valuations;
use prop::semantics::Valuation;
use prop::syntax::PropFormula as F;
use rstest::rstest;
use rstest_reuse::apply;

mod common;
use common::{props, Prop, Status};

/// Generates a formula over `p`, `q`, `r` and `s`: at most 16 rows.
fn formula() -> impl Strategy<Value = F> {
    common::formula(select(&["p", "q", "r", "s"][..]).prop_map(F::atom).boxed())
}

/// Whether `eval` agrees with `formula` on every row of its truth table.
fn agrees<E>(formula: &F, eval: E) -> bool
where
    E: Fn(&Valuation) -> Option<bool>,
{
    valuations(&formula.atoms()).all(|row| eval(&row) == formula.eval(&row))
}

proptest! {
    // snippet: NNF property
    /// The NNF of a formula is equivalent to it, and so is the NNF of its
    /// negation to its negation.
    #[test]
    fn nnf_is_equivalent(formula in formula()) {
        let nnf = Nnf::try_from(&formula).unwrap();
        proptest::prop_assert!(agrees(&formula, |row| nnf.eval(row)));
        let negation = Nnf::negation_of(&formula).unwrap();
        proptest::prop_assert!(agrees(&formula, |row| negation.eval(row).map(|value| !value)));
    }
    // end snippet

    /// The NNF prints as a formula with the same truth table.
    #[test]
    fn printed_nnf_parses_back_equivalent(formula in formula()) {
        let printed = Nnf::try_from(&formula).unwrap().to_string();
        let reparsed = printed.parse::<F>().unwrap();
        proptest::prop_assert!(agrees(&formula, |row| reparsed.eval(row)), "{}", printed);
    }
}

proptest! {
    // snippet: DNF and CNF property
    /// The DNF and CNF of a formula, distributed or read off its truth
    /// table, simplified or not, are equivalent to it.
    #[test]
    fn dnf_and_cnf_are_equivalent(formula in formula()) {
        let table = Dnf::from_truth_table(&formula).unwrap();
        proptest::prop_assert!(agrees(&formula, |row| table.eval(row)));
        let nnf = Nnf::try_from(&formula).unwrap();
        // Distribution can grow past the limit; the bound refuses it.
        if let Ok(dnf) = Dnf::by_distribution(&nnf) {
            proptest::prop_assert!(agrees(&formula, |row| dnf.eval(row)));
            let simplified = dnf.simplified();
            proptest::prop_assert!(agrees(&formula, |row| simplified.eval(row)));
        }
        if let Ok(cnf) = Cnf::by_distribution(&nnf) {
            proptest::prop_assert!(agrees(&formula, |row| cnf.eval(row)));
            let simplified = cnf.simplified();
            proptest::prop_assert!(agrees(&formula, |row| simplified.eval(row)));
        }
    }
    // end snippet
}

/// What the simplified normal forms say: an unsatisfiable proposition has
/// no consistent conjunction, a valid one no clause without a complementary
/// pair.
#[apply(props)]
fn simplified_forms_reveal_the_status(#[case] prop: Prop) {
    let formula = prop.text().parse::<F>().expect("unexpected parse failure");
    let dnf = Dnf::try_from(&formula).unwrap();
    let cnf = Cnf::try_from(&formula).unwrap();
    let status = match (dnf.conjunctions().is_empty(), cnf.clauses().is_empty()) {
        (true, _) => Status::Unsat,
        (false, true) => Status::Valid,
        (false, false) => Status::Contingent,
    };
    assert_eq!(
        status,
        prop.status(),
        "{}: DNF {dnf}, CNF {cnf}",
        prop.text()
    );
}

/// The NNF of every proposition of the set is equivalent to it.
#[apply(props)]
fn the_nnf_of_every_proposition_is_equivalent_to_it(#[case] prop: Prop) {
    let formula = prop.text().parse::<F>().expect("unexpected parse failure");
    let nnf = Nnf::try_from(&formula).unwrap();
    assert!(agrees(&formula, |row| nnf.eval(row)), "{nnf}");
}
