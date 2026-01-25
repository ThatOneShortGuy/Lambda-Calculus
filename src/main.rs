mod parser;
use std::{fmt::Display, rc::Rc, str::FromStr};

use winnow::Parser;

use crate::parser::parse_term;

#[derive(Debug, Clone, PartialEq)]
pub enum Term<'s> {
    Paren((Rc<Term<'s>>, Rc<Term<'s>>)),
    Var(&'s str),
    Fun((&'s str, Rc<Term<'s>>)),
}

impl<'s> Term<'s> {
    pub fn var(s: &'s str) -> Self {
        Self::Var(s)
    }

    pub fn paren(t1: Term<'s>, t2: Term<'s>) -> Self {
        Self::Paren((Rc::new(t1), Rc::new(t2)))
    }

    pub fn fun(s: &'s str, t: Term<'s>) -> Self {
        Self::Fun((s, Rc::new(t)))
    }
}

impl<'s> FromStr for Term<'s> {
    type Err = winnow::error::ContextError;

    fn from_str(mut s: &str) -> Result<Self, Self::Err> {
        parse_term.parse_next(&mut s)
    }
}

impl<'s> Display for Term<'s> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Term::Paren((t1, t2)) => write!(f, "({t1} {t2})"),
            Term::Var(s) => write!(f, "{s}"),
            Term::Fun(t) => write!(f, "λ{}.{}", t.0, t.1),
        }
    }
}

fn main() {}
