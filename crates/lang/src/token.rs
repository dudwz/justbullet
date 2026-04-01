use logos::Logos;

#[derive(Logos, Debug, Clone, PartialEq, Eq, Hash)]
#[logos(skip r"[ \t\n\r]+")]
#[logos(skip(r"#[^\n]*", allow_greedy = true))]
pub enum Token {
    // Keywords
    #[token("step")]
    Step,
    #[token("main")]
    Main,
    #[token("run")]
    Run,
    #[token("load")]
    Load,
    #[token("as")]
    As,
    #[token("capture")]
    Capture,
    #[token("from")]
    From,
    #[token("header")]
    Header,
    #[token("body")]
    Body,
    #[token("proxy")]
    Proxy,
    #[token("normalize")]
    Normalize,
    #[token("rotate")]
    Rotate,
    #[token("json")]
    Json,
    #[token("html")]
    Html,
    #[token("regex")]
    Regex,
    #[token("response_header")]
    ResponseHeader,
    #[token("proxies")]
    Proxies,
    #[token("trim")]
    Trim,
    #[token("lowercase")]
    Lowercase,
    #[token("uppercase")]
    Uppercase,
    #[token("format")]
    Format,
    #[token("replace")]
    Replace,
    #[token("fail_if")]
    FailIf,
    #[token("retry_if")]
    RetryIf,
    #[token("success_if")]
    SuccessIf,

    // HTTP methods
    #[token("GET")]
    Get,
    #[token("POST")]
    Post,
    #[token("PUT")]
    Put,
    #[token("DELETE")]
    Delete,
    #[token("PATCH")]
    Patch,

    // Delimiters & punctuation
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token(",")]
    Comma,

    // Literals
    #[regex(r#""[^"]*""#)]
    #[regex(r"'[^']*'")]
    StringLit,

    // @resource references
    #[regex(r"@[a-zA-Z_][a-zA-Z0-9_]*")]
    Resource,

    // Identifiers (lowest priority, keywords win)
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Ident,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Token::Step => "step",
            Token::Main => "main",
            Token::Run => "run",
            Token::Load => "load",
            Token::As => "as",
            Token::Capture => "capture",
            Token::From => "from",
            Token::Header => "header",
            Token::Body => "body",
            Token::Proxy => "proxy",
            Token::Normalize => "normalize",
            Token::Rotate => "rotate",
            Token::Json => "json",
            Token::Html => "html",
            Token::Regex => "regex",
            Token::ResponseHeader => "response_header",
            Token::Proxies => "proxies",
            Token::Trim => "trim",
            Token::Lowercase => "lowercase",
            Token::Uppercase => "uppercase",
            Token::Format => "format",
            Token::Replace => "replace",
            Token::FailIf => "fail_if",
            Token::RetryIf => "retry_if",
            Token::SuccessIf => "success_if",
            Token::Get => "GET",
            Token::Post => "POST",
            Token::Put => "PUT",
            Token::Delete => "DELETE",
            Token::Patch => "PATCH",
            Token::LBrace => "'{'",
            Token::RBrace => "'}'",
            Token::Comma => "','",
            Token::StringLit => "string literal",
            Token::Resource => "@resource",
            Token::Ident => "identifier",
        })
    }
}

pub type Span = std::ops::Range<usize>;

pub fn lex(src: &str) -> (Vec<(Token, Span)>, Vec<Span>) {
    let mut tokens = Vec::new();
    let mut errors = Vec::new();

    let lexer = Token::lexer(src);
    for (result, span) in lexer.spanned() {
        match result {
            Ok(tok) => tokens.push((tok, span)),
            Err(()) => errors.push(span),
        }
    }

    (tokens, errors)
}
