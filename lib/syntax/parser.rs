//! Parsing: from tokens to a formula, by recursive descent.

// snippet: lib/syntax/parser.rs
use alloc::vec;
use core::iter::Peekable;
use core::result;
use core::str::FromStr;

use crate::syntax::lexer::{tokenize, Spanned, Token};
use crate::syntax::{ParseError, PropFormula as F, TooDeep};

/// Parses a formula from concrete syntax.
///
/// # Errors
///
/// Returns a [`ParseError`] locating the first character or token that does
/// not fit the grammar, or [`ParseError::TooDeep`] when the nesting exceeds
/// what the parser accepts.
impl FromStr for F {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self> {
        let mut parser = Parser {
            tokens: tokenize(s)?.into_iter().peekable(),
            depth: 0,
        };
        let formula = parser.prop()?;

        match parser.tokens.next() {
            Some(Spanned { offset, token }) => Err(ParseError::UnexpectedToken {
                offset,
                found: token.to_string(),
            }),
            None => Ok(formula),
        }
    }
}

/// Result of a production of the grammar.
type Result<T> = result::Result<T, ParseError>;

/// Recursive descent parser over the token stream.
///
/// One method per production of the grammar, so the precedence of the
/// connectives — `<=>` < `=>` < `\/` < `/\` < `~` — is the order in which the
/// methods call each other.  `=>` associates to the right, every other binary
/// connective to the left.
struct Parser {
    /// The tokens not consumed yet.
    tokens: Peekable<vec::IntoIter<Spanned>>,
    /// Number of [`Parser::nested`] calls in progress.
    depth: usize,
}

impl Parser {
    /// Consumes the current token if it is `token`, and returns its offset.
    fn eat(&mut self, token: &Token) -> Option<usize> {
        self.tokens
            .next_if(|spanned| spanned.token == *token)
            .map(|spanned| spanned.offset)
    }

    /// Runs `production` one nesting level deeper, failing past
    /// [`F::MAX_HEIGHT`].
    ///
    /// Negations and parentheses are the only productions that recurse;
    /// counting them bounds the parser's own stack.  Each costs at most one
    /// level of height in the formula it parses to: a `~` is a negation, and
    /// the printer only parenthesises a binary connective.  So what the
    /// printer writes for a formula at most [`F::MAX_HEIGHT`] high never
    /// nests deeper than that, and parses back.
    fn nested(&mut self, offset: usize, production: fn(&mut Self) -> Result<F>) -> Result<F> {
        if self.depth == F::MAX_HEIGHT {
            return Err(ParseError::TooDeep { offset });
        }
        self.depth = self.depth.saturating_add(1);
        let result = production(self);
        self.depth = self.depth.saturating_sub(1);
        result
    }

    /// `prop ::= iff`.
    fn prop(&mut self) -> Result<F> {
        self.iff()
    }

    /// `iff ::= implies (<=> implies)*`, folded to the left.
    fn iff(&mut self) -> Result<F> {
        let mut formula = self.implies()?;
        while let Some(offset) = self.eat(&Token::Iff) {
            formula = F::try_iff(formula, self.implies()?)
                .map_err(|TooDeep| ParseError::TooDeep { offset })?;
        }
        Ok(formula)
    }

    /// `implies ::= or (=> or)*`, folded to the right: `=>` associates to the
    /// right.
    ///
    /// A loop rather than a recursion on the right operand, so a chain of `=>`
    /// takes no nesting level of its own (see [`Parser::nested`]).
    fn implies(&mut self) -> Result<F> {
        let mut premises = Vec::new();
        let mut formula = self.or()?;
        while let Some(offset) = self.eat(&Token::Implies) {
            premises.push((formula, offset));
            formula = self.or()?;
        }
        while let Some((premise, offset)) = premises.pop() {
            formula = F::try_implies(premise, formula)
                .map_err(|TooDeep| ParseError::TooDeep { offset })?;
        }
        Ok(formula)
    }

    /// `or ::= and (\/ and)*`, folded to the left.
    fn or(&mut self) -> Result<F> {
        let mut formula = self.and()?;
        while let Some(offset) = self.eat(&Token::Or) {
            formula = F::try_or(formula, self.and()?)
                .map_err(|TooDeep| ParseError::TooDeep { offset })?;
        }
        Ok(formula)
    }

    /// `and ::= not (/\ not)*`, folded to the left.
    fn and(&mut self) -> Result<F> {
        let mut formula = self.not()?;
        while let Some(offset) = self.eat(&Token::And) {
            formula = F::try_and(formula, self.not()?)
                .map_err(|TooDeep| ParseError::TooDeep { offset })?;
        }
        Ok(formula)
    }

    /// `not ::= ~ not | atom`.
    fn not(&mut self) -> Result<F> {
        match self.eat(&Token::Not) {
            Some(offset) => {
                let formula = self.nested(offset, Self::not)?;
                F::try_not(formula).map_err(|TooDeep| ParseError::TooDeep { offset })
            }
            None => self.atom(),
        }
    }

    /// `atom ::= ident | ( prop )`.
    fn atom(&mut self) -> Result<F> {
        match self.tokens.next() {
            // The lexer only makes identifiers, so the name needs no check.
            Some(Spanned {
                token: Token::Ident(name),
                ..
            }) => Ok(F::Atom { name }),
            Some(Spanned {
                offset,
                token: Token::LParen,
            }) => {
                let formula = self.nested(offset, Self::prop)?;
                if self.eat(&Token::RParen).is_none() {
                    return Err(ParseError::UnclosedParen { offset });
                }
                Ok(formula)
            }
            Some(Spanned { offset, token }) => Err(ParseError::UnexpectedToken {
                offset,
                found: token.to_string(),
            }),
            None => Err(ParseError::UnexpectedEnd),
        }
    }
}

// end snippet

#[cfg(test)]
mod tests {
    use crate::syntax::{ParseError, PropFormula as F};

    fn parse(s: &str) -> F {
        s.parse().expect("parse failure")
    }

    #[test]
    fn connectives_of_the_core() {
        let (p, q) = (F::atom("p"), F::atom("q"));
        assert_eq!(parse("p"), p);
        assert_eq!(parse("~p"), F::not(p.clone()));
        assert_eq!(parse("p /\\ q"), F::and(p.clone(), q.clone()));
        assert_eq!(parse("p \\/ q"), F::or(p, q));
    }

    #[test]
    fn implication_and_equivalence_are_kept() {
        let (p, q) = (F::atom("p"), F::atom("q"));
        assert_eq!(parse("p => q"), F::implies(p.clone(), q.clone()));
        assert!(matches!(parse("p => q"), F::Implies { .. }));
        assert_eq!(parse("p <=> q"), F::iff(p, q));
        assert!(matches!(parse("p <=> q"), F::Iff { .. }));
    }

    #[test]
    fn equivalence_associates_to_the_left() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        assert_eq!(parse("p <=> q <=> r"), F::iff(F::iff(p, q), r));
    }

    #[test]
    fn precedence_binds_tighter_than_the_grammar_order() {
        // ~ before /\ before \/ before => before <=>
        let [p, q, r, s] = ["p", "q", "r", "s"].map(F::atom);
        assert_eq!(
            parse("~p /\\ q \\/ r => s"),
            F::implies(F::or(F::and(F::not(p), q), r), s)
        );
    }

    #[test]
    fn conjunction_associates_to_the_left() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        assert_eq!(parse("p /\\ q /\\ r"), F::and(F::and(p, q), r));
    }

    #[test]
    fn implication_associates_to_the_right() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        assert_eq!(parse("p => q => r"), F::implies(p, F::implies(q, r)));
    }

    #[test]
    fn parentheses_override_precedence() {
        let [p, q, r] = ["p", "q", "r"].map(F::atom);
        assert_eq!(parse("p /\\ (q \\/ r)"), F::and(p, F::or(q, r)));
    }

    #[test]
    fn malformed_input_is_located() {
        let unexpected = |offset, found: &str| ParseError::UnexpectedToken {
            offset,
            found: found.to_owned(),
        };
        for (input, error) in [
            ("", ParseError::UnexpectedEnd),
            ("p /\\", ParseError::UnexpectedEnd),
            ("(p", ParseError::UnclosedParen { offset: 0 }),
            ("p /\\ (q r", ParseError::UnclosedParen { offset: 5 }),
            ("p)", unexpected(1, ")")),
            ("p q", unexpected(2, "q")),
            ("/\\ p", unexpected(0, "/\\")),
        ] {
            assert_eq!(input.parse::<F>(), Err(error), "{input:?}");
        }
    }

    #[test]
    fn nesting_up_to_the_limit_parses() {
        let negations = format!("{}p", "~".repeat(F::MAX_HEIGHT));
        assert_eq!(parse(&negations).height(), F::MAX_HEIGHT);

        let parentheses = format!(
            "{}p{}",
            "(".repeat(F::MAX_HEIGHT),
            ")".repeat(F::MAX_HEIGHT)
        );
        assert_eq!(parse(&parentheses), F::atom("p"));

        // n + 1 atoms make n arrows, n high.
        // The chains print back as they were written: no connective is
        // rewritten, so the size stays linear.
        let implications = vec!["p"; F::MAX_HEIGHT + 1].join(" => ");
        assert_eq!(parse(&implications).height(), F::MAX_HEIGHT);
        assert_eq!(parse(&implications).to_string(), implications);

        let equivalences = vec!["p"; F::MAX_HEIGHT + 1].join(" <=> ");
        assert_eq!(parse(&equivalences).height(), F::MAX_HEIGHT);
        assert_eq!(parse(&equivalences).to_string(), equivalences);

        let conjunctions = vec!["p"; F::MAX_HEIGHT + 1].join(" /\\ ");
        assert_eq!(parse(&conjunctions).height(), F::MAX_HEIGHT);
    }

    #[test]
    fn nesting_past_the_limit_is_an_error_not_a_stack_overflow() {
        for input in [
            format!("{}p", "~".repeat(100_000)),
            format!("{}p", "(".repeat(100_000)),
            vec!["p"; 100_000].join(" => "),
            vec!["p"; 100_000].join(" /\\ "),
            vec!["p"; 100_000].join(" <=> "),
            format!("{}p", "~".repeat(F::MAX_HEIGHT + 1)),
        ] {
            assert!(
                matches!(input.parse::<F>(), Err(ParseError::TooDeep { .. })),
                "{}...",
                input.chars().take(10).collect::<String>()
            );
        }
    }
}
