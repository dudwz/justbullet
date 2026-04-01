use justbullet_ast::primitives::{CaptureSource, HttpMethod, Transform};

use super::string::ResolvedString;

#[derive(Debug)]
pub struct Step {
    pub name: String,
    pub request: Option<Request>,
    pub headers: Vec<Header>,
    pub body: Option<ResolvedString>,
    pub captures: Vec<Capture>,
    pub proxy: Option<String>,
    pub normalizations: Vec<Normalization>,
    pub conditions: Conditions,
}

#[derive(Debug)]
pub struct Request {
    pub method: HttpMethod,
    pub url: ResolvedString,
}

#[derive(Debug)]
pub struct Header {
    pub key: String,
    pub value: ResolvedString,
}

#[derive(Debug)]
pub struct Capture {
    pub name: String,
    pub source: CaptureSource,
    pub path: String,
}

#[derive(Debug)]
pub struct Normalization {
    pub resource: String,
    pub transforms: Vec<Transform>,
}

/// All fields may be empty.
#[derive(Debug, Default)]
pub struct Conditions {
    pub fail_if: Vec<ResolvedString>,
    pub retry_if: Vec<ResolvedString>,
    pub success_if: Vec<ResolvedString>,
}
