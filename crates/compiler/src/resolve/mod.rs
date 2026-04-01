mod context;
mod lower;

use std::collections::{HashMap, HashSet};

use justbullet_ast::prelude::{
    InterpolatedString, MainStatement, Program, StepDef, StepStatement, StringSegment, TopLevel,
};
use justbullet_ast::span::Span;

use crate::{
    error::CompileError,
    ir::program::Program as IrProgram,
};

use context::Context;

pub struct Resolver<'src> {
    program: &'src Program<'src>,
    ctx: Context,
    errors: Vec<CompileError>,
    main_span: Option<Span>,
}

impl<'src> Resolver<'src> {
    pub fn new(program: &'src Program<'src>) -> Self {
        Self {
            program,
            ctx: Context::default(),
            errors: Vec::new(),
            main_span: None,
        }
    }

    pub fn resolve(mut self) -> (IrProgram, Vec<CompileError>) {
        self.collect();
        let ir = self.lower();
        self.validate_vars(&ir.order);
        (ir, self.errors)
    }

    fn collect(&mut self) {
        for item in &self.program.items {
            match item {
                TopLevel::Step(def) => {
                    let name = def.name.node.as_str().to_owned();
                    let span = def.name.span.clone();
                    if let Some(err) = self.ctx.define_step(name, span) {
                        self.errors.push(err);
                    }
                }
                TopLevel::Load(load) => {
                    let name = load.alias.node.as_str().to_owned();
                    let span = load.alias.span.clone();
                    if let Some(err) = self.ctx.define_resource(name, span) {
                        self.errors.push(err);
                    }
                }
                TopLevel::Main(main) => match &self.main_span {
                    None => self.main_span = Some(main.span.clone()),
                    Some(first) => {
                        self.errors.push(CompileError::DuplicateMainBlock {
                            first: first.clone(),
                            duplicate: main.span.clone(),
                        });
                    }
                },
            }
        }
    }

    fn lower(&mut self) -> IrProgram {
        let mut resources = Vec::new();
        let mut steps = HashMap::new();
        let mut order = Vec::new();

        for item in &self.program.items {
            match item {
                TopLevel::Load(load) => {
                    resources.push(lower::resource(load));
                }

                TopLevel::Step(def) => {
                    for spanned in &def.body {
                        match &spanned.node {
                            StepStatement::Proxy(r) => {
                                if let Err(e) =
                                    self.ctx.resolve_resource(r.node.as_str(), r.span.clone())
                                {
                                    self.errors.push(e);
                                }
                            }
                            StepStatement::Normalize { resource, .. } => {
                                if let Err(e) = self.ctx.resolve_resource(
                                    resource.node.as_str(),
                                    resource.span.clone(),
                                ) {
                                    self.errors.push(e);
                                }
                            }
                            _ => {}
                        }
                    }
                    let step = lower::step(def);
                    steps.insert(step.name.clone(), step);
                }

                TopLevel::Main(main) => {
                    for spanned in &main.statements {
                        let MainStatement::Run(target) = &spanned.node;
                        let name = target.node.as_str();
                        match self.ctx.resolve_step(name, target.span.clone()) {
                            Ok(()) => order.push(name.to_owned()),
                            Err(e) => self.errors.push(e),
                        }
                    }
                }
            }
        }

        if self.main_span.is_none() {
            self.errors.push(CompileError::MissingMainBlock);
        }

        IrProgram { resources, steps, order }
    }

    fn validate_vars(&mut self, order: &[String]) {
        let step_defs: HashMap<&str, &StepDef<'src>> = self
            .program
            .items
            .iter()
            .filter_map(|item| {
                if let TopLevel::Step(def) = item {
                    Some((def.name.node.as_str(), def))
                } else {
                    None
                }
            })
            .collect();

        let mut available: HashSet<String> = HashSet::new();

        for step_name in order {
            let Some(def) = step_defs.get(step_name.as_str()) else {
                continue; // already reported as UndefinedStep in pass 2
            };

            for spanned in &def.body {
                self.check_stmt_vars(&spanned.node, &available);
            }

            for spanned in &def.body {
                if let StepStatement::Capture { name, .. } = &spanned.node {
                    available.insert(name.node.as_str().to_owned());
                }
            }
        }
    }

    fn check_stmt_vars(&mut self, stmt: &StepStatement<'src>, available: &HashSet<String>) {
        match stmt {
            StepStatement::Request { url, .. } => self.check_interp(url, available),
            StepStatement::Header { value, .. } => self.check_interp(value, available),
            StepStatement::Body(s)
            | StepStatement::FailIf(s)
            | StepStatement::RetryIf(s)
            | StepStatement::SuccessIf(s) => self.check_interp(s, available),
            // Proxy / Normalize / Capture dont contain interpolated strings.
            StepStatement::Proxy(_)
            | StepStatement::Normalize { .. }
            | StepStatement::Capture { .. } => {}
        }
    }

    fn check_interp(&mut self, s: &InterpolatedString<'src>, available: &HashSet<String>) {
        for seg in &s.segments {
            if let StringSegment::Variable(var) = &seg.node && 
            !available.contains(*var) {
                    self.errors.push(CompileError::UndefinedVariable {
                        name: (*var).to_owned(),
                        span: seg.span.clone(),
                    });
            }
        }
    }
}
