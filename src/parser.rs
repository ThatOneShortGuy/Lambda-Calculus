use winnow::Parser;
use winnow::Result;
use winnow::ascii::alpha1;
use winnow::ascii::space1;
use winnow::combinator::alt;

use crate::Term;

pub fn parse_str<'s>(input: &mut &'s str) -> Result<&'s str> {
    alpha1.parse_next(input)
}

pub fn parse_var<'s>(input: &mut &'s str) -> Result<Term<'s>> {
    parse_str.parse_next(input).map(|s| Term::var(s))
}

pub fn parse_paren<'s>(input: &mut &'s str) -> Result<Term<'s>> {
    ("(", parse_term, space1, parse_term, ")")
        .parse_next(input)
        .map(|(_, t1, _, t2, _)| Term::paren(t1, t2))
}

pub fn parse_fun<'s>(input: &mut &'s str) -> Result<Term<'s>> {
    ("λ", parse_str, ".", parse_term)
        .parse_next(input)
        .map(|(_, s, _, t)| Term::fun(s, t))
}

pub fn parse_term<'s>(input: &mut &'s str) -> Result<Term<'s>> {
    alt((parse_var, parse_paren, parse_fun)).parse_next(input)
}

#[test]
fn test_var() {
    let string = "abc";
    let o = parse_var.parse(string).unwrap();

    assert_eq!(o, Term::var("abc"))
}

#[test]
fn test_paren() {
    let string = "(abc d)";
    let o = parse_paren.parse(string).unwrap();

    assert_eq!(o, Term::paren(Term::var("abc"), Term::var("d")))
}

#[test]
fn test_fun() {
    let string = "λa.b";
    let o = parse_fun.parse(string).unwrap();

    assert_eq!(o, Term::fun("a", Term::var("b")))
}

#[test]
fn test_term() {
    let string = "(λa.b (a b))";
    let o = parse_term.parse(string).unwrap();

    assert_eq!(
        o,
        Term::paren(
            Term::fun("a", Term::var("b")),
            Term::paren(Term::var("a"), Term::var("b"))
        )
    )
}
