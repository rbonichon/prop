use std::str::FromStr;

use anyhow::{bail, Result};

use crate::syntax::lexer::{tokenize, Token};
use crate::syntax::PropFormula as F;

impl FromStr for F {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let mut parser = Parser {
            tokens: tokenize(s)?,
            pos: 0,
        };
        let formula = parser.prop()?;

        match parser.peek() {
            Some(token) => bail!(
                "expected end of input, got {token:?} at token {}",
                parser.pos
            ),
            None => Ok(formula),
        }
    }
}

/// Recursive descent parser over the token stream.
///
/// One method per production of the grammar, so the precedence of the
/// connectives — `<=>` < `=>` < `\/` < `/\` < `~` — is the order in which the
/// methods call each other.  `=>` associates to the right, every other binary
/// connective to the left.
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    /// Consumes the current token, whatever it is.
    fn bump(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        token
    }

    /// Consumes the current token if it is `token`, and reports whether it did.
    fn eat(&mut self, token: &Token) -> bool {
        let found = self.peek() == Some(token);
        if found {
            self.pos += 1;
        }
        found
    }

    fn prop(&mut self) -> Result<F> {
        self.iff()
    }

    fn iff(&mut self) -> Result<F> {
        let mut formula = self.implies()?;
        while self.eat(&Token::Iff) {
            formula = F::iff(formula, self.implies()?);
        }
        Ok(formula)
    }

    fn implies(&mut self) -> Result<F> {
        let lhs = self.or()?;
        if self.eat(&Token::Implies) {
            Ok(F::implies(lhs, self.implies()?))
        } else {
            Ok(lhs)
        }
    }

    fn or(&mut self) -> Result<F> {
        let mut formula = self.and()?;
        while self.eat(&Token::Or) {
            formula = F::or(formula, self.and()?);
        }
        Ok(formula)
    }

    fn and(&mut self) -> Result<F> {
        let mut formula = self.not()?;
        while self.eat(&Token::And) {
            formula = F::and(formula, self.not()?);
        }
        Ok(formula)
    }

    fn not(&mut self) -> Result<F> {
        if self.eat(&Token::Not) {
            Ok(F::not(self.not()?))
        } else {
            self.atom()
        }
    }

    fn atom(&mut self) -> Result<F> {
        let pos = self.pos;
        match self.bump() {
            Some(Token::Ident(name)) => Ok(F::atom(&name)),
            Some(Token::LParen) => {
                let formula = self.prop()?;
                if !self.eat(&Token::RParen) {
                    bail!("unclosed parenthesis opened at token {pos}");
                }
                Ok(formula)
            }
            Some(token) => bail!("expected an atom, got {token:?} at token {pos}"),
            None => bail!("expected an atom, got end of input"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::syntax::PropFormula as F;

    fn parse(s: &str) -> F {
        s.parse().expect("parse failure")
    }

    /// `N` distinct fresh atoms, written into the input strings through
    /// `Display`, so no test depends on a particular atom name.
    fn atoms<const N: usize>() -> [F; N] {
        std::array::from_fn(|_| F::fresh_atom())
    }

    #[test]
    fn connectives_of_the_core() {
        let [p, q] = atoms();
        assert_eq!(parse(&format!("{p}")), p);
        assert_eq!(parse(&format!("~{p}")), F::not(p.clone()));
        assert_eq!(parse(&format!("{p} /\\ {q}")), F::and(p.clone(), q.clone()));
        assert_eq!(parse(&format!("{p} \\/ {q}")), F::or(p, q));
    }

    #[test]
    fn derived_connectives_are_desugared() {
        let [p, q] = atoms();
        assert_eq!(
            parse(&format!("{p} => {q}")),
            F::implies(p.clone(), q.clone())
        );
        assert_eq!(parse(&format!("{p} <=> {q}")), F::iff(p, q));
    }

    #[test]
    fn precedence_binds_tighter_than_the_grammar_order() {
        // ~ before /\ before \/ before => before <=>
        let [p, q, r, s] = atoms();
        assert_eq!(
            parse(&format!("~{p} /\\ {q} \\/ {r} => {s}")),
            F::implies(F::or(F::and(F::not(p), q), r), s)
        );
    }

    #[test]
    fn conjunction_associates_to_the_left() {
        let [p, q, r] = atoms();
        assert_eq!(
            parse(&format!("{p} /\\ {q} /\\ {r}")),
            F::and(F::and(p, q), r)
        );
    }

    #[test]
    fn implication_associates_to_the_right() {
        let [p, q, r] = atoms();
        assert_eq!(
            parse(&format!("{p} => {q} => {r}")),
            F::implies(p, F::implies(q, r))
        );
    }

    #[test]
    fn parentheses_override_precedence() {
        let [p, q, r] = atoms();
        assert_eq!(
            parse(&format!("{p} /\\ ({q} \\/ {r})")),
            F::and(p, F::or(q, r))
        );
    }

    #[test]
    fn malformed_input_is_an_error() {
        let [p, q] = atoms();
        for input in [
            String::new(),
            format!("{p} /\\"),
            format!("({p}"),
            format!("{p})"),
            format!("{p} {q}"),
            format!("/\\ {p}"),
        ] {
            assert!(
                input.parse::<F>().is_err(),
                "{input:?} should not have parsed"
            );
        }
    }
}
