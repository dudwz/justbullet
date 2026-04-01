pub mod error;
pub mod ir;
mod resolve;

use justbullet_ast::prelude::Program;

pub use error::CompileError;
pub use ir::Program as IrProgram;

/// Compile a parsed AST into a resolved IR program.
///
/// Treat the IR as invalid when the error list is non-empty
pub fn compile<'src>(program: &Program<'src>) -> (IrProgram, Vec<CompileError>) {
    resolve::Resolver::new(program).resolve()
}
