use justbullet_ast::prelude::{
    InterpolatedString, LoadDirective, LoadKind, LoadOption, StepDef, StepStatement, StringSegment,
};

use crate::ir::{
    program::{Resource, ResourceKind, ResourceOption},
    step::{Capture, Conditions, Header, Normalization, Request, Step},
    string::{ResolvedString, StringPart},
};

pub(super) fn interp(s: &InterpolatedString<'_>) -> ResolvedString {
    if let [seg] = s.segments.as_slice() && 
        let StringSegment::Literal(lit) = &seg.node {
            return ResolvedString::Static((*lit).to_owned());
    }

    let parts = s
        .segments
        .iter()
        .map(|seg| match &seg.node {
            StringSegment::Literal(lit) => StringPart::Literal((*lit).to_owned()),
            StringSegment::Variable(var) => StringPart::Variable((*var).to_owned()),
        })
        .collect();

    ResolvedString::Interpolated(parts)
}

pub(super) fn resource(d: &LoadDirective<'_>) -> Resource {
    Resource {
        kind: match d.kind {
            LoadKind::Proxies => ResourceKind::Proxies,
        },
        path: d.path.node.as_str().to_owned(),
        name: d.alias.node.as_str().to_owned(),
        options: d
            .options
            .iter()
            .map(|opt| match opt {
                LoadOption::Rotate => ResourceOption::Rotate,
            })
            .collect(),
    }
}

/// Reference validation (proxy names, variable scope) is done by the caller
/// before this function is invoked.
pub(super) fn step(def: &StepDef<'_>) -> Step {
    let mut out = Step {
        name: def.name.node.as_str().to_owned(),
        request: None,
        headers: Vec::new(),
        body: None,
        captures: Vec::new(),
        proxy: None,
        normalizations: Vec::new(),
        conditions: Conditions::default(),
    };

    for spanned in &def.body {
        match &spanned.node {
            StepStatement::Request { method, url } => {
                out.request = Some(Request {
                    method: *method,
                    url: interp(url),
                });
            }
            StepStatement::Header { key, value } => {
                out.headers.push(Header {
                    key: (*key).to_owned(),
                    value: interp(value),
                });
            }
            StepStatement::Body(s) => {
                out.body = Some(interp(s));
            }
            StepStatement::Capture { name, source, path } => {
                out.captures.push(Capture {
                    name: name.node.as_str().to_owned(),
                    source: *source,
                    path: path.node.as_str().to_owned(),
                });
            }
            StepStatement::Proxy(r) => {
                out.proxy = Some(r.node.as_str().to_owned());
            }
            StepStatement::Normalize { resource, transforms } => {
                out.normalizations.push(Normalization {
                    resource: resource.node.as_str().to_owned(),
                    transforms: transforms.clone(),
                });
            }
            StepStatement::FailIf(s) => out.conditions.fail_if.push(interp(s)),
            StepStatement::RetryIf(s) => out.conditions.retry_if.push(interp(s)),
            StepStatement::SuccessIf(s) => out.conditions.success_if.push(interp(s)),
        }
    }

    out
}
