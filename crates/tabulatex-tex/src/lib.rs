//! Span-preserving LaTeX parser and minimal-diff writer for tabulatex (ADR 0003).

pub mod ast;
pub mod parser;
pub mod writer;

pub use ast::{BlockKind, BlockNode, Span, TexDocument};
pub use parser::parse_tex;
pub use writer::{apply_edits, serialize_block, SpanEdit, WriteError};
