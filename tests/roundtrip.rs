//! Round trip between abstract and concrete syntax.
#![expect(
    clippy::tests_outside_test_module,
    reason = "an integration test file is a test crate of its own"
)]

use proptest::prelude::{prop_oneof, proptest, ProptestConfig, Strategy};

use prop::syntax::PropFormula as F;
use rstest::rstest;
use rstest_reuse::apply;

mod common;
use common::props;

// snippet: Round-trip property
/// Generates a formula of the core abstract syntax, built through the public
/// constructors, all six connectives included.
fn formula() -> impl Strategy<Value = F> {
    let atom = "[a-zA-Z_][a-zA-Z0-9_]{0,3}".prop_map(F::atom);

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

proptest! {
    // 4x the 256-case default: the generator branches five ways at each of five
    // levels, so the shapes that stress the printer's parenthesisation are a
    // small fraction of what it can emit.  `PROPTEST_CASES` still overrides it.
    #![proptest_config(ProptestConfig { cases: 1024, ..ProptestConfig::default() })]

    /// Printing then parsing is the identity on abstract syntax: the printer
    /// must emit every parenthesis the parser needs to rebuild the same tree.
    #[test]
    fn print_then_parse_is_the_identity(formula in formula()) {
        let printed = formula.to_string();
        let reparsed = printed.parse::<F>();

        proptest::prop_assert!(reparsed.is_ok(), "{printed} did not parse back: {:?}", reparsed.unwrap_err());
        proptest::prop_assert_eq!(&formula, &reparsed.unwrap(), "printed as {}", printed);
    }
}
// end snippet

// snippet: Weak round trip
/// Printing does not give back the string that was parsed: the printer drops
/// the parentheses it does not need.
#[rstest]
#[case::redundant_parentheses(r"(p /\ q) \/ r", r"p /\ q \/ r")]
#[case::implication_nests_to_the_right("p => (q => r)", "p => q => r")]
fn printing_rewrites_the_string(#[case] input: &str, #[case] printed: &str) {
    let formula = input.parse::<F>().expect("unexpected parse failure");
    assert_eq!(formula.to_string(), printed);
}

/// The round trip holds on abstract syntax instead: what the printer writes
/// parses back to the formula it was printed from.
#[apply(props)]
fn printing_then_parsing_keeps_the_tree(#[case] prop: &str) {
    let formula = prop.parse::<F>().expect("unexpected parse failure");
    let printed = formula.to_string();
    assert_eq!(
        printed.parse::<F>().ok(),
        Some(formula),
        "printed as {printed}"
    );
}
// end snippet
