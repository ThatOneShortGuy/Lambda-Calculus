use winnow::{
    LocatingSlice,
    error::{ContextError, ParseError},
};

#[derive(Debug)]
pub struct TermError {
    title: String,
    message: String,
    expected: Option<String>,
    patch: Option<String>,
    // Byte spans are tracked, rather than line and column.
    // This makes it easier to operate on programmatically
    // and doesn't limit us to one definition for column count
    // which can depend on the output medium and application.
    span: std::ops::Range<usize>,
    input: String,
}

impl TermError {
    // Avoiding `From` so `winnow` types don't become part of our public API
    pub(crate) fn from_parse(error: ParseError<LocatingSlice<&str>, ContextError>) -> Self {
        // The default renderer for `ContextError` is still used but that can be
        // customized as well to better fit your needs.
        let mut expected = Vec::new();
        let mut message = Vec::new();

        for c in error.inner().context() {
            match c {
                winnow::error::StrContext::Label(l) => message.push(*l),
                winnow::error::StrContext::Expected(l) => expected.push(l),
                _ => todo!(),
            }
        }

        let title = message
            .get(0)
            .map(|it| String::from("Invalid ") + it)
            .unwrap_or("Unexpected EOF".to_string());

        let message = "Failed parsing for ".to_string() + &message.join(" <- ");
        let input = (*error.input()).to_string();
        // Assume the error span is only for the first `char`.
        let span = error.char_span();

        let patch = expected
            .iter()
            .filter_map(|&s| match s {
                winnow::error::StrContextValue::CharLiteral(c) => Some(c.to_string()),
                winnow::error::StrContextValue::StringLiteral(s) => Some(s.to_string()),
                _ => None,
            })
            .next();

        let expected = if expected.len() > 0 {
            Some(
                String::from("expected one of ")
                    + &expected
                        .iter()
                        .map(|expected| format!("`{}`", expected))
                        .reduce(|acc, n| acc + ", " + &n)
                        .unwrap(),
            )
        } else {
            None
        };

        Self {
            message,
            span,
            input,
            title,
            expected,
            patch,
        }
    }
}

impl std::fmt::Display for TermError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use annotate_snippets::{
            AnnotationKind, Level, Patch, Renderer, Snippet, renderer::DecorStyle,
        };

        let mut snippet = Snippet::source(&self.input)
            .line_start(self.span.start)
            .annotation(
                AnnotationKind::Primary
                    .span(self.span.clone())
                    .label(&self.message),
            );

        let patch = self.patch.as_ref().map(|patch| {
            Snippet::source(&self.input)
                .line_start(self.span.start)
                .patch(Patch::new(self.span.start..self.span.start, patch))
        });

        if let Some(s) = &self.expected {
            snippet = snippet.annotation(AnnotationKind::Context.span(self.span.clone()).label(s));
        }

        let level = Level::ERROR.primary_title(&self.title).element(snippet);

        let mut report = vec![level];

        if let Some(patch) = patch {
            let help = Level::HELP
                .primary_title("you might have meant to add the following")
                .element(patch);
            report.push(help);
        }

        let renderer = Renderer::styled().decor_style(DecorStyle::Unicode);
        let rendered = renderer.render(&report);
        rendered.fmt(f)
    }
}

impl std::error::Error for TermError {}
