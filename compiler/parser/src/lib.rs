//! Parser for E Language.
//!
//! One parser, one AST and one diagnostic engine serve both French and
//! English source modes. See [`parser::parse`].

mod messages;
pub mod parser;

pub use parser::{parse, ParseOutput};
