use crate::ident::Ident;
use crate::load::LoadDirective;
use crate::span::{Span, Spanned};
use crate::step::StepDef;

// Top-level program.
#[derive(Debug)]
pub struct Program<'src> {
    pub items: Vec<TopLevel<'src>>,
    pub span: Span,
}

#[derive(Debug)]
pub enum TopLevel<'src> {
    Step(StepDef<'src>),
    Main(MainBlock<'src>),
    Load(LoadDirective<'src>),
}

/// `main { run step1; run step2; ... }`
#[derive(Debug)]
pub struct MainBlock<'src> {
    pub statements: Vec<Spanned<MainStatement<'src>>>,
    pub span: Span,
}

#[derive(Debug)]
pub enum MainStatement<'src> {
    Run(Spanned<Ident<'src>>),
}
