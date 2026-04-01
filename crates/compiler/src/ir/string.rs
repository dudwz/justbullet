/// An owned string value that may reference runtime variables.
#[derive(Debug, Clone)]
pub enum ResolvedString {
    /// No variable references, the value is fully known at compile time.
    Static(String),
    /// One or more variable references that must be interpolated at runtime.
    Interpolated(Vec<StringPart>),
}

#[derive(Debug, Clone)]
pub enum StringPart {
    Literal(String),
    /// The variable name (without `${}`).
    Variable(String),
}

impl ResolvedString {
    pub fn is_static(&self) -> bool {
        matches!(self, Self::Static(_))
    }
}
