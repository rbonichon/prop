//! Truth tables: deciding a formula by enumerating the valuations of its
//! atoms.
//!
//! A formula's truth table has one row per [`Valuation`] of its
//! [`PropFormula::atoms`], and [`valuations`] enumerates them: a formula is a
//! tautology when it is true on every row, satisfiable when it is true on
//! one.

use alloc::collections::BTreeSet;
use core::fmt;

use crate::logic::{ProofStatus, Prover, SatStatus};
use crate::semantics::{holds, valuations, Valuation, Valuations};
use crate::syntax::{PropFormula, Var};

// snippet: Checkers
/// A valuation under which `formula` is false, the first in truth-table
/// order, or `None` when it is a tautology.
#[must_use]
pub fn counterexample(formula: &PropFormula) -> Option<Valuation> {
    valuations(&formula.atoms()).find(|row| !holds(formula, row))
}

/// Whether `formula` is true under every valuation of its atoms.
#[must_use]
pub fn is_tautology(formula: &PropFormula) -> bool {
    counterexample(formula).is_none()
}

/// Whether `formula` is true under some valuation of its atoms.
#[must_use]
pub fn is_satisfiable(formula: &PropFormula) -> bool {
    valuations(&formula.atoms()).any(|row| holds(formula, &row))
}
// end snippet

// snippet: TruthTable
/// The truth table of a formula as a [`Prover`]: ground truth for the
/// others, in time exponential in the number of atoms.
///
/// The rows are read lazily, and each answer reads only as many as it needs.
/// Every row read on the way is remembered by its outcome: the first row
/// found true is the model, the first found false the counterexample.  So
/// whichever of [`Prover::sat`] and [`Prover::prove`] is asked second reads
/// only rows the first did not, and none at all when the first met its
/// witness on the way; repeating a question never reads a row again.
#[derive(Debug, Clone)]
pub struct TruthTable {
    /// The formula decided.
    formula: PropFormula,
    /// The rows not read yet.
    rows: Valuations,
    /// The number of rows read so far.
    rows_read: usize,
    /// The first row read under which the formula is true.
    model: Option<Valuation>,
    /// The first row read under which the formula is false.
    counterexample: Option<Valuation>,
}

impl TruthTable {
    /// The truth table of `formula`, no row read yet.
    #[must_use]
    pub fn new(formula: PropFormula) -> Self {
        let rows = valuations(&formula.atoms());
        Self {
            formula,
            rows,
            rows_read: 0,
            model: None,
            counterexample: None,
        }
    }

    /// The number of rows read so far: what the answers have cost.
    #[must_use]
    pub const fn rows_read(&self) -> usize {
        self.rows_read
    }

    /// Reads rows until `answered` holds or the rows run out, remembering
    /// the first true and the first false row.
    fn read_until(&mut self, answered: fn(&Self) -> bool) {
        while !answered(self) {
            let Some(valuation) = self.rows.next() else {
                return;
            };
            self.rows_read = self.rows_read.saturating_add(1);
            let witness = if holds(&self.formula, &valuation) {
                &mut self.model
            } else {
                &mut self.counterexample
            };
            if witness.is_none() {
                *witness = Some(valuation);
            }
        }
    }
}

impl From<PropFormula> for TruthTable {
    /// [`TruthTable::new`].
    fn from(formula: PropFormula) -> Self {
        Self::new(formula)
    }
}

impl Prover for TruthTable {
    fn sat(&mut self) -> SatStatus {
        self.read_until(|table| table.model.is_some());
        self.model.clone().map_or(SatStatus::Unsat, SatStatus::Sat)
    }

    fn prove(&mut self) -> ProofStatus {
        self.read_until(|table| table.counterexample.is_some());
        self.counterexample
            .clone()
            .map_or(ProofStatus::Proved, ProofStatus::Countered)
    }
}
// end snippet

/// The truth table of several formulas over the union of their atoms, to
/// print.
///
/// Its [`fmt::Display`] gives a header of atoms and formulas, then one line
/// of 0 and 1 per row, each value in the middle of its column, every line
/// between bars: meant for a handful of atoms, since `n` atoms make `2^n`
/// rows.  No formulas make no atoms: a header and one row without cells.
///
/// Columns are as wide as their titles in characters, so they line up on a
/// terminal only when every character of the names takes one column, as
/// ASCII ones do: an atom named `日本` is two characters but four columns.
#[derive(Debug, Clone)]
pub struct Printout<'formulas> {
    /// The atoms of all the formulas, in column order.
    atoms: BTreeSet<Var>,
    /// The formulas, one column each after the atoms.
    formulas: &'formulas [PropFormula],
}

impl<'formulas> Printout<'formulas> {
    /// The truth table of `formulas`.
    #[must_use]
    pub fn new(formulas: &'formulas [PropFormula]) -> Self {
        let atoms = formulas.iter().flat_map(PropFormula::atoms).collect();
        Self { atoms, formulas }
    }

    /// The atoms, in column order.
    #[must_use]
    pub const fn atoms(&self) -> &BTreeSet<Var> {
        &self.atoms
    }

    /// The rows: the value of each atom, then of each formula.
    pub fn rows(&self) -> impl Iterator<Item = Vec<bool>> + '_ {
        valuations(&self.atoms).map(|valuation| {
            let values: Vec<bool> = self
                .formulas
                .iter()
                .map(|formula| holds(formula, &valuation))
                .collect();
            valuation.into_values().chain(values).collect()
        })
    }
}

// snippet: Printout
impl fmt::Display for Printout<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let formulas = self.formulas.iter().map(ToString::to_string);
        let titles: Vec<String> = self.atoms.iter().cloned().chain(formulas).collect();
        writeln!(f, "| {} |", titles.join(" | "))?;
        for row in self.rows() {
            let cells = row.iter().zip(&titles);
            let line: Vec<String> = cells
                .map(|(&value, title)| format!("{:^1$}", u8::from(value), title.chars().count()))
                .collect();
            writeln!(f, "| {} |", line.join(" | "))?;
        }
        Ok(())
    }
}
// end snippet

#[cfg(test)]
mod tests {
    use super::{counterexample, is_satisfiable, is_tautology, Printout, TruthTable};
    use crate::logic::{ProofStatus, Prover as _, SatStatus};
    use crate::semantics::Valuation;
    use crate::syntax::PropFormula as F;

    /// Past 64 atoms the counter could not start; the odometer stops on the
    /// first row that answers.
    #[test]
    fn a_hundred_atoms_are_decided_on_the_first_rows() {
        let count: usize = 100;
        let atoms = || (0..count).map(|index| F::atom(format!("p{index:02}")));
        let conjunction = F::and_all(atoms()).unwrap();
        let all_false = counterexample(&conjunction).unwrap();
        assert!(all_false.values().all(|value| !value));
        assert!(!is_tautology(&conjunction));

        let disjunction = F::or_all(atoms()).unwrap();
        assert!(is_satisfiable(&disjunction));
    }

    #[test]
    fn the_checkers_decide_small_formulas() {
        let parse = |text: &str| text.parse::<F>().unwrap();
        assert!(is_tautology(&parse(r"p \/ ~p")));
        assert!(!is_satisfiable(&parse(r"p /\ ~p")));
        let implication = parse("p => q");
        assert!(is_satisfiable(&implication));
        assert_eq!(
            counterexample(&implication),
            Some(Valuation::from([
                ("p".to_owned(), true),
                ("q".to_owned(), false)
            ]))
        );
    }

    /// The valuation of `p` and `q`.
    fn pq(p_value: bool, q_value: bool) -> Valuation {
        Valuation::from([("p".to_owned(), p_value), ("q".to_owned(), q_value)])
    }

    #[test]
    fn a_contingent_formula_answers_the_second_question_from_the_first() {
        // `~p /\ q` is false on row 00, true on row 01.
        let mut table = TruthTable::new(r"~p /\ q".parse().unwrap());
        assert_eq!(table.sat(), SatStatus::Sat(pq(false, true)));
        assert_eq!(table.rows_read(), 2);
        // Row 00 was read on the way: the counterexample is known.
        assert_eq!(table.prove(), ProofStatus::Countered(pq(false, false)));
        assert_eq!(table.rows_read(), 2);
    }

    #[test]
    fn each_question_reads_only_the_rows_it_needs() {
        // `p => q` is true on row 00 and first false on row 10.
        let mut table = TruthTable::new("p => q".parse().unwrap());
        assert_eq!(table.sat(), SatStatus::Sat(pq(false, false)));
        assert_eq!(table.rows_read(), 1);
        assert_eq!(table.prove(), ProofStatus::Countered(pq(true, false)));
        assert_eq!(table.rows_read(), 3);
        // Asked again, neither question reads a row.
        assert_eq!(table.sat(), SatStatus::Sat(pq(false, false)));
        assert_eq!(table.prove(), ProofStatus::Countered(pq(true, false)));
        assert_eq!(table.rows_read(), 3);
    }

    #[test]
    fn valid_and_unsatisfiable_formulas_read_every_row_once() {
        let mut valid = TruthTable::new(r"p \/ ~p".parse().unwrap());
        assert_eq!(valid.prove(), ProofStatus::Proved);
        assert!(matches!(valid.sat(), SatStatus::Sat(_)));
        assert_eq!(valid.rows_read(), 2);

        let mut unsat = TruthTable::new(r"p /\ ~p".parse().unwrap());
        assert_eq!(unsat.sat(), SatStatus::Unsat);
        assert!(matches!(unsat.prove(), ProofStatus::Countered(_)));
        assert_eq!(unsat.rows_read(), 2);
    }

    #[test]
    fn a_table_prints_each_value_under_its_column() {
        let formulas = [r"p /\ q", r"p /\ q => p"].map(|text| text.parse::<F>().unwrap());
        assert_eq!(
            Printout::new(&formulas).to_string(),
            "\
| p | q | p /\\ q | p /\\ q => p |
| 0 | 0 |   0    |      1      |
| 0 | 1 |   0    |      1      |
| 1 | 0 |   0    |      1      |
| 1 | 1 |   1    |      1      |
"
        );
    }
}
