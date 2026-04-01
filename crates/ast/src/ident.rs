use std::fmt;

/// An identifier for step names, variable names, run targets and so on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Ident<'src>(pub &'src str);

impl<'src> Ident<'src> {
    pub fn as_str(&self) -> &'src str {
        self.0
    }
}

impl fmt::Display for Ident<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// An `@name` resource reference. Stored without the leading `@`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceRef<'src>(pub &'src str);

impl<'src> ResourceRef<'src> {
    pub fn as_str(&self) -> &'src str {
        self.0
    }
}

impl fmt::Display for ResourceRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PathStr<'src>(pub &'src str);

impl<'src> PathStr<'src> {
    pub fn as_str(&self) -> &'src str {
        self.0
    }
}

impl fmt::Display for PathStr<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
