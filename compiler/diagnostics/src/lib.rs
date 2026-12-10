//! Diagnostics infrastructure for the E Language compiler.
//!
//! This crate is deliberately dependency-free. It defines source positions
//! ([`Span`]), source files with line/column mapping ([`SourceFile`]),
//! structured [`Diagnostic`]s with stable codes, a [`Diagnostics`] bag, and a
//! plain-text renderer suitable for terminals and CI logs.

mod diagnostic;
mod locale;
mod source;
mod span;

pub use diagnostic::{render, Diagnostic, Diagnostics, Severity};
pub use locale::Locale;
pub use source::SourceFile;
pub use span::Span;
