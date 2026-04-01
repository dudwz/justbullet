use crate::ident::{PathStr, ResourceRef};
use crate::span::{Span, Spanned};

/// `load proxies "file.txt" as @pool rotate`
#[derive(Debug)]
pub struct LoadDirective<'src> {
    pub kind: LoadKind,
    pub path: Spanned<PathStr<'src>>,
    pub alias: Spanned<ResourceRef<'src>>,
    pub options: Vec<LoadOption>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum LoadKind {
    Proxies,
}

#[derive(Debug, Clone)]
pub enum LoadOption {
    Rotate,
}
