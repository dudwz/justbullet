use std::collections::HashMap;

use justbullet_ast::span::Span;

use crate::error::CompileError;

/// Tracks all names defined during the collect pass.
#[derive(Default)]
pub struct Context {
    steps: HashMap<String, Span>,
    resources: HashMap<String, Span>,
}

impl Context {
    /// Returns a `DuplicateStep` error if the name was already defined.
    pub fn define_step(&mut self, name: String, span: Span) -> Option<CompileError> {
        self.steps
            .insert(name.clone(), span.clone())
            .map(|first| CompileError::DuplicateStep { name, first, duplicate: span })
    }

    /// Returns a `DuplicateResource` error if the name was already defined.
    pub fn define_resource(&mut self, name: String, span: Span) -> Option<CompileError> {
        self.resources
            .insert(name.clone(), span.clone())
            .map(|first| CompileError::DuplicateResource { name, first, duplicate: span })
    }

    /// Returns `UndefinedStep` on failure.
    pub fn resolve_step(&self, name: &str, span: Span) -> Result<(), CompileError> {
        if self.steps.contains_key(name) {
            Ok(())
        } else {
            Err(CompileError::UndefinedStep { name: name.to_owned(), span })
        }
    }

    /// Returns `UndefinedResource` on failure.
    pub fn resolve_resource(&self, name: &str, span: Span) -> Result<(), CompileError> {
        if self.resources.contains_key(name) {
            Ok(())
        } else {
            Err(CompileError::UndefinedResource { name: name.to_owned(), span })
        }
    }
}
