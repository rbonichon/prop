//! Prints the truth table of formulas as an org table, for the blog post, or
//! as plain text, for the terminal.
//!
//! ```text
//! cargo run --example truth_table -- 'p /\ q' 'p /\ q => p'
//! cargo run --example truth_table -- --text 'p /\ q' 'p /\ q => p'
//! ```
//!
//! One column per atom of any of the formulas, in sorted order, then one per
//! formula; one row per valuation, 0 for false and 1 for true.  In the org
//! table, a column-group row separates the atoms from the formulas, and the
//! headers are in TeX; with `--text`, the headers are in concrete syntax.

use core::error::Error;
use std::env;
use std::io::{self, Write as _};
use std::process::ExitCode;

use prop::syntax::PropFormula;
use prop::truth_table::Printout;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _unreported = writeln!(io::stderr().lock(), "error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The flag that asks for plain text rather than an org table.
const TEXT: &str = "--text";

/// Parses the formulas given as arguments and prints their table, as an org
/// table or, after [`TEXT`], as plain text.
fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args().skip(1).peekable();
    let text = arguments.next_if(|argument| argument == TEXT).is_some();
    let formulas = arguments
        .map(|argument| argument.parse::<PropFormula>())
        .collect::<Result<Vec<_>, _>>()?;
    if formulas.is_empty() {
        return Err("usage: cargo run --example truth_table -- [--text] FORMULA...".into());
    }
    let mut out = io::stdout().lock();
    if text {
        write!(out, "{}", Printout::new(&formulas))?;
    } else {
        for line in truth_table(&formulas) {
            writeln!(out, "{line}")?;
        }
    }
    Ok(())
}

// snippet: Truth table generator
/// The lines of the org table of `formulas`.
fn truth_table(formulas: &[PropFormula]) -> Vec<String> {
    let table = Printout::new(formulas);
    let atoms = table.atoms();

    let mut groups = vec![String::new(); atoms.len().saturating_add(formulas.len())];
    if let Some(last_atom) = atoms.len().checked_sub(1) {
        set(&mut groups, last_atom, ">");
    }
    set(&mut groups, atoms.len(), "<");
    set(&mut groups, 0, "/");

    let header: Vec<String> = atoms
        .iter()
        .map(|atom| format!("${atom}$"))
        .chain(formulas.iter().map(|formula| format!("${}$", tex(formula))))
        .collect();

    let mut rows = vec![groups, header];
    rows.extend(table.rows().map(|row| {
        row.into_iter()
            .map(|value| u8::from(value).to_string())
            .collect()
    }));
    org(&rows)
}

/// Puts `marker` in column `index` of the column-group row, if it exists.
fn set(groups: &mut [String], index: usize, marker: &str) {
    if let Some(cell) = groups.get_mut(index) {
        marker.clone_into(cell);
    }
}

/// `formula` in TeX: the connectives of the concrete syntax become
/// `\lnot`, `\land`, `\lor`, `\Rightarrow` and `\Leftrightarrow`.
fn tex(formula: &PropFormula) -> String {
    formula
        .to_string()
        .replace("<=>", r"\Leftrightarrow")
        .replace("=>", r"\Rightarrow")
        .replace(r"\/", r"\lor")
        .replace(r"/\", r"\land")
        .replace('~', r"\lnot ")
}
// end snippet

/// Lays out `rows` as an org table, columns padded to their widest cell, the
/// first two rows (column groups and header) above a rule.
fn org(rows: &[Vec<String>]) -> Vec<String> {
    let columns = rows.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..columns)
        .map(|column| {
            rows.iter()
                .filter_map(|row| row.get(column))
                .map(|cell| cell.chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    let line = |row: &Vec<String>| {
        let cells: Vec<String> = row
            .iter()
            .zip(&widths)
            .map(|(cell, &width)| format!("{cell:<width$}"))
            .collect();
        format!("| {} |", cells.join(" | "))
    };
    let rule = widths
        .iter()
        .map(|&width| "-".repeat(width.saturating_add(2)))
        .collect::<Vec<_>>()
        .join("+");

    let mut lines = vec!["#+attr_html: :class truth-table".to_owned()];
    for (index, row) in rows.iter().enumerate() {
        lines.push(line(row));
        if index == 1 {
            lines.push(format!("|{rule}|"));
        }
    }
    lines
}
