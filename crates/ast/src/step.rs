use crate::expressions::InterpolatedString;
use crate::ident::{Ident, PathStr, ResourceRef};
use crate::primitives::{CaptureSource, HttpMethod, Transform};
use crate::span::{Span, Spanned};

/// `step <name> { ... }`
#[derive(Debug)]
pub struct StepDef<'src> {
    pub name: Spanned<Ident<'src>>,
    pub body: Vec<Spanned<StepStatement<'src>>>,
    pub span: Span,
}

#[derive(Debug)]
pub enum StepStatement<'src> {
    Request {
        method: HttpMethod,
        url: InterpolatedString<'src>,
    },
    Header {
        key: &'src str,
        value: InterpolatedString<'src>,
    },
    Body(InterpolatedString<'src>),
    Capture {
        name: Spanned<Ident<'src>>,
        source: CaptureSource,
        path: Spanned<PathStr<'src>>,
    },
    Proxy(Spanned<ResourceRef<'src>>),
    Normalize {
        resource: Spanned<ResourceRef<'src>>,
        transforms: Vec<Transform>,
    },
    FailIf(InterpolatedString<'src>),
    RetryIf(InterpolatedString<'src>),
    SuccessIf(InterpolatedString<'src>),
}
