//! Bundled Tectonic LaTeX compiler and friendly TeX log diagnostics.

pub mod coordinator;
pub mod diagnostics;
pub mod engine;

pub use coordinator::{CompileCoordinator, CompileJobHandle};
pub use diagnostics::{parse_tex_log, CompileDiagnostic, DiagnosticCode, DiagnosticSeverity};
pub use engine::{compile_project, CompileError, CompileOptions, CompileProgress, CompileResult};
