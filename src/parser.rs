use std::ops::Range;

use winnow::{
    LocatingSlice, ModalResult, Parser,
    ascii::{alphanumeric1, multispace0, multispace1, space0},
    combinator::{alt, cut_err, fail, trace},
    error::{ParserError, StrContext, StrContextValue},
    stream::{AsChar, Stream, StreamIsPartial},
};

use crate::Term;

pub fn parse_str<'s>(input: &mut LocatingSlice<&'s str>) -> ModalResult<(&'s str, Range<usize>)> {
    trace("parse_str", alphanumeric1.with_span()).parse_next(input)
}

pub fn spaced<Input, Output, Error, ParseNext>(
    mut parser: ParseNext,
) -> impl Parser<Input, Output, Error>
where
    Input: Stream + StreamIsPartial,
    Error: ParserError<Input>,
    ParseNext: Parser<Input, Output, Error>,
    <Input as Stream>::Token: AsChar + Clone,
{
    winnow::combinator::trace("spaced", move |input: &mut Input| {
        let _ = multispace0.parse_next(input)?;
        let o2 = parser.parse_next(input)?;
        multispace0.parse_next(input).map(|_| o2)
    })
}

pub fn parse_var<'s>(input: &mut LocatingSlice<&'s str>) -> ModalResult<(Term<'s>, Range<usize>)> {
    trace(
        "parse_var",
        parse_str
            .with_span()
            .context(StrContext::Label("var parse"))
            .context(StrContext::Expected(StrContextValue::Description(
                "variable",
            ))),
    )
    .parse_next(input)
    .map(|((s, _), r)| (Term::var(s), r))
}

pub fn parse_paren<'s>(
    input: &mut LocatingSlice<&'s str>,
) -> ModalResult<(Term<'s>, Range<usize>)> {
    trace(
        "paren expr",
        (
            "(",
            space0,
            cut_err(parse_term.context(StrContext::Label("paren term 1"))),
            cut_err(multispace1).context(StrContext::Expected(StrContextValue::StringLiteral(" "))),
            cut_err(parse_term.context(StrContext::Label("paren term 2"))),
            space0,
            cut_err(")")
                .context(StrContext::Label("closing paren"))
                .context(StrContext::Expected(StrContextValue::CharLiteral(')'))),
        ),
    )
    .with_span()
    .parse_next(input)
    .map(|((_, _, (t1, _), _, (t2, _), _, _), r)| (Term::paren(t1, t2), r))
}

pub fn parse_fun<'s>(input: &mut LocatingSlice<&'s str>) -> ModalResult<(Term<'s>, Range<usize>)> {
    trace(
        "parse_fun",
        (
            "λ",
            cut_err(spaced(parse_str))
                .context(StrContext::Label("variable definition in lambda"))
                .context(StrContext::Expected(StrContextValue::Description(
                    "variable definition",
                ))),
            cut_err(".").context(StrContext::Expected(StrContextValue::CharLiteral('.'))),
            multispace0,
            cut_err(parse_term).context(StrContext::Label("applicant term")),
        )
            .with_span(),
    )
    .parse_next(input)
    .map(|((_, s, _, _, t), r)| (Term::fun(s.0, t.0), r))
}

pub fn parse_term<'s>(input: &mut LocatingSlice<&'s str>) -> ModalResult<(Term<'s>, Range<usize>)> {
    alt((
        parse_fun,
        parse_var,
        parse_paren,
        fail.context(StrContext::Label("term"))
            .context(StrContext::Expected(StrContextValue::Description(
                "variable",
            )))
            .context(StrContext::Expected(StrContextValue::CharLiteral('(')))
            .context(StrContext::Expected(StrContextValue::CharLiteral('λ'))),
    ))
    .parse_next(input)
}

#[test]
fn test_var() {
    let string = "abc";
    let o = parse_var.parse(LocatingSlice::new(string)).unwrap().0;

    assert_eq!(o, Term::var("abc"))
}

#[test]
fn test_paren() {
    let string = "(abc d)";
    let o = parse_paren.parse(LocatingSlice::new(string)).unwrap().0;

    assert_eq!(o, Term::paren(Term::var("abc"), Term::var("d")))
}

#[test]
fn test_fun() {
    let string = "λ a . b";
    let o = parse_fun.parse(LocatingSlice::new(string)).unwrap().0;

    assert_eq!(o, Term::fun("a", Term::var("b")))
}

#[test]
fn test_term() {
    let string = "λc.(λa.b (a b))";
    let o = parse_term.parse(LocatingSlice::new(string)).unwrap().0;

    assert_eq!(
        o,
        Term::fun(
            "c",
            Term::paren(
                Term::fun("a", Term::var("b")),
                Term::paren(Term::var("a"), Term::var("b"))
            )
        )
    )
}
