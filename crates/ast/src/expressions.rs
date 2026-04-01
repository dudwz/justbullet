use crate::span::{Span, Spanned};

/// A string that may contain `${variable}` interpolations.
#[derive(Debug)]
pub struct InterpolatedString<'src> {
    pub segments: Vec<Spanned<StringSegment<'src>>>,
    pub span: Span,
}

#[derive(Debug)]
pub enum StringSegment<'src> {
    Literal(&'src str),
    Variable(&'src str),
}
