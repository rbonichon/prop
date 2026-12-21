use proptest::prelude::{prop_oneof, proptest, ProptestConfig, Strategy};

use prop::syntax::PropFormula as F;

/// Generates a formula of the core abstract syntax, built through the public
/// constructors — so `implies` and `iff` contribute their desugared shapes.
fn formula() -> impl Strategy<Value = F> {
    let atom = "[a-zA-Z_][a-zA-Z0-9_]{0,3}".prop_map(|name: String| F::atom(&name));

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
