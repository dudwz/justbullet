use chumsky::{
    input::{Input as _, MappedInput},
    prelude::*,
    recovery::skip_then_retry_until,
};
use justbullet_ast::prelude::{Program, TopLevel};
use justbullet_ast::span::Span;

use crate::token::Token;

type ParserInput<'src> = MappedInput<'src, Token, SimpleSpan, &'src [(Token, SimpleSpan)]>;
type E<'src> = extra::Err<Rich<'src, Token, SimpleSpan>>;

fn to_span(s: SimpleSpan) -> Span {
    s.start..s.end
}

mod source {
    use chumsky::span::SimpleSpan;
    use justbullet_ast::prelude::{InterpolatedString, StringSegment};
    use justbullet_ast::span::{Span, Spanned};

    /// Strips the leading `@` from an `@resource` token.
    pub(super) fn resource_name(src: &str, span: SimpleSpan) -> &str {
        slice(src, span)
            .strip_prefix('@')
            .expect("@resource token must start with '@'")
    }

    pub(super) fn unquote(src: &str, span: SimpleSpan) -> &str {
        let s = &src[span.start..span.end];
        s.strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .or_else(|| s.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
            .unwrap_or(s)
    }

    pub(super) fn slice(src: &str, span: SimpleSpan) -> &str {
        &src[span.start..span.end]
    }

    /// Split `s` (unquoted) on `${variable}` boundaries.
    pub(super) fn parse_interpolated(s: &str, span: Span) -> InterpolatedString<'_> {
        const OPEN: &str = "${";
        const CLOSE: &str = "}";

        // Offset where `s` begins.
        let content_start = span.start + 1;
        let spanned = |seg, start, end| {
            Spanned::new(seg, (content_start + start)..(content_start + end))
        };

        let mut segments = Vec::new();
        let mut cursor = 0usize;

        while let Some(rel) = s[cursor..].find(OPEN) {
            let open = cursor + rel;

            if open > cursor {
                segments.push(spanned(StringSegment::Literal(&s[cursor..open]), cursor, open));
            }

            let inner_start = open + OPEN.len();
            match s[inner_start..].find(CLOSE) {
                Some(inner_len) => {
                    let close = inner_start + inner_len;
                    // Span covers the full `${...}` including both delimiters.
                    segments.push(spanned(
                        StringSegment::Variable(&s[inner_start..close]),
                        open,
                        close + CLOSE.len(),
                    ));
                    cursor = close + CLOSE.len();
                }
                None => {
                    segments.push(spanned(StringSegment::Literal(&s[open..]), open, s.len()));
                    cursor = s.len();
                    break;
                }
            }
        }

        if cursor < s.len() {
            segments.push(spanned(StringSegment::Literal(&s[cursor..]), cursor, s.len()));
        }

        InterpolatedString { segments, span }
    }
}

mod tokens {
    use chumsky::prelude::*;
    use justbullet_ast::prelude::HttpMethod;

    use super::{E, ParserInput};
    use crate::token::Token;

    pub(super) fn string_lit<'src>() -> impl Parser<'src, ParserInput<'src>, SimpleSpan, E<'src>> {
        just(Token::StringLit)
            .map_with(|_, e| e.span())
            .labelled("string literal")
    }

    pub(super) fn resource_span<'src>(
    ) -> impl Parser<'src, ParserInput<'src>, SimpleSpan, E<'src>> {
        just(Token::Resource)
            .map_with(|_, e| e.span())
            .labelled("@resource")
    }

    /// Accepts any token that works as an identifier, including keywords
    /// so names like `step format { }` or `capture from from json "…"` parse.
    pub(super) fn any_ident<'src>() -> impl Parser<'src, ParserInput<'src>, SimpleSpan, E<'src>> {
        select! {
            Token::Ident     => (),
            Token::Step      => (),
            Token::Main      => (),
            Token::Run       => (),
            Token::Load      => (),
            Token::As        => (),
            Token::Capture   => (),
            Token::From      => (),
            Token::Header    => (),
            Token::Body      => (),
            Token::Proxy     => (),
            Token::Normalize => (),
            Token::Rotate    => (),
            Token::Json           => (),
            Token::Html           => (),
            Token::Regex          => (),
            Token::ResponseHeader => (),
            Token::Proxies        => (),
            Token::Trim      => (),
            Token::Lowercase => (),
            Token::Uppercase => (),
            Token::Format    => (),
            Token::Replace   => (),
            Token::FailIf    => (),
            Token::RetryIf   => (),
            Token::SuccessIf => (),
            Token::Get       => (),
            Token::Post      => (),
            Token::Put       => (),
            Token::Delete    => (),
            Token::Patch     => (),
        }
        .map_with(|_, e| e.span())
        .labelled("identifier")
    }

    pub(super) fn http_method<'src>(
    ) -> impl Parser<'src, ParserInput<'src>, HttpMethod, E<'src>> {
        select! {
            Token::Get    => HttpMethod::Get,
            Token::Post   => HttpMethod::Post,
            Token::Put    => HttpMethod::Put,
            Token::Delete => HttpMethod::Delete,
            Token::Patch  => HttpMethod::Patch,
        }
        .labelled("HTTP method")
    }
}

mod statements {
    use chumsky::prelude::*;
    use justbullet_ast::prelude::{
        CaptureSource, Ident, InterpolatedString, PathStr, ResourceRef, StepStatement, Transform,
    };
    use justbullet_ast::span::Spanned;

    use super::{
        source::{parse_interpolated, resource_name, slice, unquote},
        tokens::{any_ident, http_method, resource_span, string_lit},
        to_span, E, ParserInput,
    };
    use crate::token::Token;

    pub(super) fn keyword_interp_stmt<'src>(
        src: &'src str,
        keyword: Token,
        wrap: fn(InterpolatedString<'src>) -> StepStatement<'src>,
    ) -> impl Parser<'src, ParserInput<'src>, StepStatement<'src>, E<'src>> {
        just(keyword)
            .ignore_then(string_lit())
            .map(move |span| wrap(parse_interpolated(unquote(src, span), to_span(span))))
    }

    pub(super) fn step_statement<'src>(
        src: &'src str,
    ) -> impl Parser<'src, ParserInput<'src>, StepStatement<'src>, E<'src>> {
        let request = http_method()
            .then(string_lit())
            .map(move |(method, url_span)| StepStatement::Request {
                method,
                url: parse_interpolated(unquote(src, url_span), to_span(url_span)),
            });

        let header = just(Token::Header)
            .ignore_then(string_lit())
            .then(string_lit())
            .map(move |(key_span, val_span)| StepStatement::Header {
                key: unquote(src, key_span),
                value: parse_interpolated(unquote(src, val_span), to_span(val_span)),
            });

        let capture_source = choice((
            just(Token::Json).to(CaptureSource::Json),
            just(Token::Html).to(CaptureSource::Html),
            just(Token::Regex).to(CaptureSource::Regex),
            just(Token::ResponseHeader).to(CaptureSource::ResponseHeader),
        ))
        .labelled("capture source");

        let capture = just(Token::Capture)
            .ignore_then(any_ident())
            .then_ignore(just(Token::From))
            .then(capture_source)
            .then(string_lit())
            .map(move |((name_span, source), path_span)| StepStatement::Capture {
                name: Spanned::new(Ident(slice(src, name_span)), to_span(name_span)),
                source,
                path: Spanned::new(PathStr(unquote(src, path_span)), to_span(path_span)),
            });

        let proxy = just(Token::Proxy)
            .ignore_then(resource_span())
            .map(move |span| {
                StepStatement::Proxy(Spanned::new(
                    ResourceRef(resource_name(src, span)),
                    to_span(span),
                ))
            });

        let transform = choice((
            just(Token::Trim).to(Transform::Trim),
            just(Token::Lowercase).to(Transform::Lowercase),
            just(Token::Uppercase).to(Transform::Uppercase),
            just(Token::Format).to(Transform::Format),
            just(Token::Replace).to(Transform::Replace),
        ));

        let normalize = just(Token::Normalize)
            .ignore_then(resource_span())
            .then(
                transform
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::LBrace), just(Token::RBrace)),
            )
            .map(move |(res_span, transforms)| StepStatement::Normalize {
                resource: Spanned::new(ResourceRef(resource_name(src, res_span)), to_span(res_span)),
                transforms,
            });

        choice((
            request,
            header,
            capture,
            proxy,
            normalize,
            keyword_interp_stmt(src, Token::Body, StepStatement::Body),
            keyword_interp_stmt(src, Token::FailIf, StepStatement::FailIf),
            keyword_interp_stmt(src, Token::RetryIf, StepStatement::RetryIf),
            keyword_interp_stmt(src, Token::SuccessIf, StepStatement::SuccessIf),
        ))
    }
}

mod blocks {
    use chumsky::prelude::*;
    use justbullet_ast::prelude::{
        Ident, LoadDirective, LoadKind, LoadOption, MainBlock, MainStatement, PathStr, ResourceRef,
        StepDef,
    };
    use justbullet_ast::span::Spanned;

    use chumsky::recovery::skip_then_retry_until;

    use super::{
        source::{resource_name, slice, unquote},
        statements::step_statement,
        tokens::{any_ident, resource_span, string_lit},
        to_span, E, ParserInput,
    };
    use crate::token::Token;

    pub(super) fn step_def<'src>(
        src: &'src str,
    ) -> impl Parser<'src, ParserInput<'src>, StepDef<'src>, E<'src>> {
        just(Token::Step)
            .ignore_then(any_ident())
            .then(
                step_statement(src)
                    .recover_with(skip_then_retry_until(
                        any().ignored(),
                        just(Token::RBrace).ignored().or(end()),
                    ))
                    .map_with(|stmt, e| Spanned::new(stmt, to_span(e.span())))
                    .repeated()
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::LBrace), just(Token::RBrace)),
            )
            .map_with(move |(name_span, body), e: &mut _| StepDef {
                name: Spanned::new(Ident(slice(src, name_span)), to_span(name_span)),
                body,
                span: to_span(e.span()),
            })
    }

    pub(super) fn main_block<'src>(
        src: &'src str,
    ) -> impl Parser<'src, ParserInput<'src>, MainBlock<'src>, E<'src>> {
        let run_stmt = just(Token::Run)
            .ignore_then(any_ident())
            .map_with(move |name_span, e: &mut _| {
                Spanned::new(
                    MainStatement::Run(Spanned::new(
                        Ident(slice(src, name_span)),
                        to_span(name_span),
                    )),
                    to_span(e.span()),
                )
            });

        just(Token::Main)
            .ignore_then(
                run_stmt
                    .repeated()
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::LBrace), just(Token::RBrace)),
            )
            .map_with(|statements, e: &mut _| MainBlock {
                statements,
                span: to_span(e.span()),
            })
    }

    pub(super) fn load_directive<'src>(
        src: &'src str,
    ) -> impl Parser<'src, ParserInput<'src>, LoadDirective<'src>, E<'src>> {
        let load_option = just(Token::Rotate).to(LoadOption::Rotate);

        just(Token::Load)
            .ignore_then(just(Token::Proxies).to(LoadKind::Proxies))
            .then(string_lit())
            .then_ignore(just(Token::As))
            .then(resource_span())
            .then(load_option.repeated().collect::<Vec<_>>())
            .map_with(
                move |(((kind, path_span), alias_span), options), e: &mut _| LoadDirective {
                    kind,
                    path: Spanned::new(PathStr(unquote(src, path_span)), to_span(path_span)),
                    alias: Spanned::new(
                        ResourceRef(resource_name(src, alias_span)),
                        to_span(alias_span),
                    ),
                    options,
                    span: to_span(e.span()),
                },
            )
    }
}

fn program<'src>(
    src: &'src str,
) -> impl Parser<'src, ParserInput<'src>, Program<'src>, E<'src>> {
    let sync = choice((
        just(Token::Step).ignored(),
        just(Token::Main).ignored(),
        just(Token::Load).ignored(),
    ))
    .or(end());

    choice((
        blocks::step_def(src).map(TopLevel::Step),
        blocks::main_block(src).map(TopLevel::Main),
        blocks::load_directive(src).map(TopLevel::Load),
    ))
    .recover_with(skip_then_retry_until(any().ignored(), sync))
    .repeated()
    .collect::<Vec<_>>()
    .map_with(|items, e: &mut _| Program { items, span: to_span(e.span()) })
}

pub fn parse<'src>(
    src: &'src str,
    tokens: &'src [(Token, SimpleSpan)],
) -> (Option<Program<'src>>, Vec<Rich<'src, Token, SimpleSpan>>) {
    let eoi = SimpleSpan::from(src.len()..src.len());
    let input = tokens.split_token_span(eoi);
    program(src).parse(input).into_output_errors()
}
