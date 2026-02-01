mod error;
mod parser;
use std::{collections::HashMap, error::Error, fmt::Display};

use const_format::formatcp;
use winnow::{LocatingSlice, Parser, combinator::eof, error::StrContextValue};

use crate::{error::TermError, parser::parse_term};

#[derive(Debug, Clone, PartialEq)]
pub enum Term<'s> {
    Paren(Box<Term<'s>>, Box<Term<'s>>),
    Var(&'s str),
    Fun(&'s str, Box<Term<'s>>),
}

impl<'s> Term<'s> {
    pub fn var(s: &'s str) -> Self {
        Self::Var(s)
    }

    pub fn paren(t1: Term<'s>, t2: Term<'s>) -> Self {
        Self::Paren(Box::new(t1), Box::new(t2))
    }

    pub fn fun(s: &'s str, t: Term<'s>) -> Self {
        Self::Fun(s, Box::new(t))
    }

    fn _beta_reduce<'a>(
        self,
        binding_variables: &'a mut HashMap<&'s str, Term<'s>>,
    ) -> Result<Self, String> {
        match self {
            // Applies expr2 to expr 1
            Term::Paren(expr1, expr2) => match *expr1 {
                Term::Fun(var, term) => {
                    if let Some(var) = binding_variables.insert(var, *expr2.clone()) {
                        return Err(format!(
                            "Duplicate variable definitions `{var}` found from applied paren"
                        ));
                    };
                    let result = term._beta_reduce(binding_variables);
                    binding_variables.remove(var).expect("Should remove the variable, something has gone catastrophically wrong with my assumptions otherwise");
                    result
                }
                other => Ok(Self::paren(
                    other._beta_reduce(binding_variables)?,
                    expr2._beta_reduce(binding_variables)?,
                )),
            },
            Term::Var(s) => Ok(binding_variables
                .get(s)
                .map(|t| t.to_owned())
                .unwrap_or(Term::var(s))),
            Term::Fun(s, expr) => {
                // On variable name collision, use the most recently defined variable name
                if let Some(term) = binding_variables.remove(s) {
                    let result = Term::fun(s, expr._beta_reduce(binding_variables)?);
                    binding_variables.insert(s, term);

                    return Ok(result);
                }
                Ok(Term::fun(s, expr._beta_reduce(binding_variables)?))
            }
        }
    }

    pub fn beta_reduce(self) -> Result<Self, String> {
        let mut map = HashMap::new();
        self._beta_reduce(&mut map)
    }
}

impl<'s> TryFrom<&'s str> for Term<'s> {
    type Error = TermError;

    fn try_from(value: &'s str) -> Result<Self, Self::Error> {
        let value = LocatingSlice::new(value);
        let parsed = (
            parse_term,
            eof.context(winnow::error::StrContext::Label("EOF"))
                .context(winnow::error::StrContext::Expected(
                    StrContextValue::Description("EOF"),
                )),
        )
            .parse(value);
        parsed.map_err(|e| TermError::from_parse(e)).map(|t| t.0.0)
    }
}

impl<'s> Display for Term<'s> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Term::Paren(t1, t2) => write!(f, "({t1} {t2})"),
            Term::Var(s) => write!(f, "{s}"),
            Term::Fun(t1, t2) => write!(f, "λ{}.{}", t1, t2),
        }
    }
}

pub const TRUE: &'static str = "λa.λb.a";
pub const FALSE: &'static str = "λa.λb.b";
pub const NOT: &'static str = formatcp!("λx.((x {FALSE}) {TRUE})");

fn main() -> Result<(), Box<dyn Error>> {
    let l = formatcp!("({NOT} {TRUE})");

    let mut t = match Term::try_from(l) {
        Ok(t) => t,
        Err(e) => {
            panic!("{}", e.to_string())
        }
    };

    println!("{t}");
    loop {
        let new_t = t.clone().beta_reduce()?;

        if new_t == t {
            break;
        }
        println!("{new_t}");

        t = new_t;
    }

    Ok(())
}
