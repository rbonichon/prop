//! Benchmarks of the provers, with Criterion: how long each takes to answer
//! both questions, satisfiability then validity, from its construction, on
//! families of formulas of growing size.
//!
//! ```text
//! cargo bench --bench provers                       # everything
//! cargo bench --bench provers -- contradiction      # one family
//! cargo bench --bench provers -- 'tableaux/'        # one prover
//! cargo bench --bench provers -- --save-baseline before
//! cargo bench --bench provers -- --baseline before  # compare a change
//! ```
//!
//! `just bench` takes the same arguments.  Criterion writes its reports,
//! HTML included, under `target/criterion/`.  Numbers compare only on the
//! same machine; the work behind them is pinned down by the expansion and
//! branch counts of `tests/tableaux.rs`.

#![expect(
    clippy::expect_used,
    reason = "a benchmark that cannot build its input has nothing to measure"
)]

use core::hint::black_box;
use core::time::Duration;

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, BenchmarkId, Criterion};
use prop::logic::Prover;
use prop::syntax::PropFormula;
use prop::tableaux::{Tableaux, ThroughDnf};
use prop::truth_table::TruthTable;

/// A family of formulas: its name and the formula of size `n`.
struct Family {
    /// The name of the benchmark group.
    name: &'static str,
    /// The formula of size `n`, in concrete syntax.
    formula: fn(usize) -> String,
}

/// The families.
const FAMILIES: [Family; 4] = [
    // Contingent: 2^n branches, the first one open.
    Family {
        name: "pairs",
        formula: pairs,
    },
    // Unsatisfiable at the root of the tableau, above 2^n branches.
    Family {
        name: "contradiction",
        formula: contradiction,
    },
    // Valid: every row of the truth table to read.
    Family {
        name: "excluded-middle",
        formula: excluded_middle,
    },
    // Contingent: the lazy tableau needs n expansions per question, while the
    // DNF of the formula and of its negation have 2^(n-1) each.
    Family {
        name: "equivalences",
        formula: equivalences,
    },
];

/// The sizes each family is measured at.
const SIZES: [usize; 4] = [4, 8, 12, 16];

/// The most atoms a truth table is benchmarked on: past it, one run takes
/// seconds (`2^atoms` rows).
const MAX_TABLE_ATOMS: usize = 16;

/// `(q0 \/ r0) /\ ... /\ (q<n-1> \/ r<n-1>)`.
fn pairs(count: usize) -> String {
    let parts: Vec<String> = (0..count)
        .map(|index| format!(r"(q{index} \/ r{index})"))
        .collect();
    parts.join(r" /\ ")
}

/// `p /\ ~p /\` the pairs of `count`.
fn contradiction(count: usize) -> String {
    format!(r"p /\ ~p /\ {}", pairs(count))
}

/// `(p0 \/ ~p0) /\ ... /\ (p<n-1> \/ ~p<n-1>)`.
fn excluded_middle(count: usize) -> String {
    let parts: Vec<String> = (0..count)
        .map(|index| format!(r"(p{index} \/ ~p{index})"))
        .collect();
    parts.join(r" /\ ")
}

/// `p0 <=> p1 <=> ... <=> p<n-1>`.
fn equivalences(count: usize) -> String {
    let atoms: Vec<String> = (0..count).map(|index| format!("p{index}")).collect();
    atoms.join(" <=> ")
}

/// Asks `prover` both questions.
fn answer<P>(mut prover: P)
where
    P: Prover,
{
    let _answers = black_box((prover.sat(), prover.prove()));
}

/// Benchmarks the prover `P` on `formula`, as `name` at `size`, unless `P`
/// refuses to be built from it.
fn bench<P>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &str,
    size: usize,
    formula: &PropFormula,
) where
    P: Prover + TryFrom<PropFormula>,
{
    if P::try_from(formula.clone()).is_err() {
        return;
    }
    let _measured =
        group.bench_with_input(BenchmarkId::new(name, size), formula, |bencher, input| {
            bencher.iter(|| {
                if let Ok(prover) = P::try_from(input.clone()) {
                    answer(prover);
                }
            });
        });
}

/// Benchmarks every prover on every family, at every size it can take.
fn provers(criterion: &mut Criterion) {
    for family in &FAMILIES {
        let mut group = criterion.benchmark_group(family.name);
        let _configured = group
            .sample_size(10)
            .warm_up_time(Duration::from_millis(500));
        for size in SIZES {
            let text = (family.formula)(size);
            let formula: PropFormula = text.parse().expect("the families parse");
            if formula.atoms().len() <= MAX_TABLE_ATOMS {
                bench::<TruthTable>(&mut group, "truth table", size, &formula);
            }
            bench::<Tableaux>(&mut group, "tableaux", size, &formula);
            bench::<ThroughDnf>(&mut group, "tableaux via DNF", size, &formula);
        }
        group.finish();
    }
}

/// Runs the benchmarks, with the options `cargo bench` passes on: what
/// `criterion_group!` and `criterion_main!` expand to, without their
/// undocumented items.
fn main() {
    let mut criterion = Criterion::default().configure_from_args();
    provers(&mut criterion);
    criterion.final_summary();
}
