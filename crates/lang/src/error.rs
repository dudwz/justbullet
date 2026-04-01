use ariadne::{Label, Report, ReportKind, Source};
use chumsky::prelude::*;
use std::ops::Range;

use crate::token::Token;

pub struct Diagnostic {
    pub level: ReportKind<'static>,
    pub message: String,
    pub span: Range<usize>,
    pub label: String,
}

impl Diagnostic {
    pub fn error(
        span: Range<usize>,
        message: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            level: ReportKind::Error,
            message: message.into(),
            span,
            label: label.into(),
        }
    }

    pub fn warning(
        span: Range<usize>,
        message: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            level: ReportKind::Warning,
            message: message.into(),
            span,
            label: label.into(),
        }
    }

    pub fn emit(self, src: &str) {
        let source = Source::from(src);
        Report::build(self.level, self.span.clone())
            .with_message(self.message)
            .with_label(Label::new(self.span).with_message(self.label))
            .finish()
            .eprint(&source)
            .unwrap();
    }
}

pub fn report_lex_errors(src: &str, errors: &[Range<usize>]) {
    for span in errors {
        Diagnostic::error(
            span.clone(),
            "unexpected character",
            format!("unexpected `{}`", &src[span.clone()]),
        )
        .emit(src);
    }
}

pub fn report_parse_errors(src: &str, errors: &[Rich<'_, Token, SimpleSpan>]) {
    for err in errors {
        let span = err.span();
        Diagnostic::error(
            span.start..span.end,
            format!("{err}"),
            format!("{}", err.reason()),
        )
        .emit(src);
    }
}
