use std::collections::HashMap;

use super::step::Step;

#[derive(Debug)]
pub struct Program {
    /// All `load` directives, in source order.
    pub resources: Vec<Resource>,
    /// All `step` blocks keyed by name for fast lookup.
    pub steps: HashMap<String, Step>,
    /// Execution order derived from the `main` block.
    pub order: Vec<String>,
}

#[derive(Debug)]
pub struct Resource {
    pub kind: ResourceKind,
    /// The file path (unquoted).
    pub path: String,
    /// The `@alias` name (without `@`).
    pub name: String,
    pub options: Vec<ResourceOption>,
}

#[derive(Debug, Clone)]
pub enum ResourceKind {
    Proxies,
}

#[derive(Debug, Clone)]
pub enum ResourceOption {
    Rotate,
}
