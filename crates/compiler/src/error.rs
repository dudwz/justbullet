use ariadne::{Color, Label, Report, ReportKind, Source};

use justbullet_ast::span::Span;

#[derive(Debug)]
pub enum CompileError {
    /// A step name is defined more than once.
    DuplicateStep {
        name: String,
        first: Span,
        duplicate: Span,
    },
    /// A resource alias is defined more than once.
    DuplicateResource {
        name: String,
        first: Span,
        duplicate: Span,
    },
    /// More than one `main { }` block exists.
    DuplicateMainBlock {
        first: Span,
        duplicate: Span,
    },
    /// A `run` statement references a step that was never defined.
    UndefinedStep {
        name: String,
        span: Span,
    },
    /// A `proxy` or `normalize` statement references a resource that was never loaded.
    UndefinedResource {
        name: String,
        span: Span,
    },
    /// An interpolated string references a variable that was never captured.
    UndefinedVariable {
        name: String,
        span: Span,
    },
    /// The script has no `main { }` block.
    MissingMainBlock,
}

impl CompileError {
    pub fn emit(&self, src: &str) {
        let source = Source::from(src);
        match self {
            CompileError::DuplicateStep { name, first, duplicate } => {
                Report::build(ReportKind::Error, duplicate.clone())
                    .with_message(format!("step `{name}` is defined more than once"))
                    .with_label(
                        Label::new(duplicate.clone())
                            .with_message("duplicate definition here")
                            .with_color(Color::Red),
                    )
                    .with_label(
                        Label::new(first.clone())
                            .with_message("first defined here")
                            .with_color(Color::Blue),
                    )
                    .finish()
                    .eprint(&source)
                    .unwrap();
            }

            CompileError::DuplicateResource { name, first, duplicate } => {
                Report::build(ReportKind::Error, duplicate.clone())
                    .with_message(format!("resource `@{name}` is loaded more than once"))
                    .with_label(
                        Label::new(duplicate.clone())
                            .with_message("duplicate load here")
                            .with_color(Color::Red),
                    )
                    .with_label(
                        Label::new(first.clone())
                            .with_message("first loaded here")
                            .with_color(Color::Blue),
                    )
                    .finish()
                    .eprint(&source)
                    .unwrap();
            }

            CompileError::DuplicateMainBlock { first, duplicate } => {
                Report::build(ReportKind::Error, duplicate.clone())
                    .with_message("only one `main` block is allowed")
                    .with_label(
                        Label::new(duplicate.clone())
                            .with_message("second `main` block here")
                            .with_color(Color::Red),
                    )
                    .with_label(
                        Label::new(first.clone())
                            .with_message("first `main` block here")
                            .with_color(Color::Blue),
                    )
                    .finish()
                    .eprint(&source)
                    .unwrap();
            }

            CompileError::UndefinedStep { name, span } => {
                Report::build(ReportKind::Error, span.clone())
                    .with_message(format!("undefined step `{name}`"))
                    .with_label(
                        Label::new(span.clone())
                            .with_message("no step with this name was defined")
                            .with_color(Color::Red),
                    )
                    .finish()
                    .eprint(&source)
                    .unwrap();
            }

            CompileError::UndefinedResource { name, span } => {
                Report::build(ReportKind::Error, span.clone())
                    .with_message(format!("undefined resource `@{name}`"))
                    .with_label(
                        Label::new(span.clone())
                            .with_message("no `load` directive with this alias was found")
                            .with_color(Color::Red),
                    )
                    .finish()
                    .eprint(&source)
                    .unwrap();
            }

            CompileError::UndefinedVariable { name, span } => {
                Report::build(ReportKind::Error, span.clone())
                    .with_message(format!("undefined variable `{name}`"))
                    .with_label(
                        Label::new(span.clone())
                            .with_message(
                                "this variable was not captured in any preceding step",
                            )
                            .with_color(Color::Red),
                    )
                    .finish()
                    .eprint(&source)
                    .unwrap();
            }

            CompileError::MissingMainBlock => {
                eprintln!("error: script has no `main {{ }}` block");
            }
        }
    }
}
