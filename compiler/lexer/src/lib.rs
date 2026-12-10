//! The bilingual lexer for the E Language compiler.
//!
//! The lexer recognises French and English source through two keyword
//! dictionaries in [`keywords`], while producing one shared [`TokenKind`]
//! universe. Bilingual parity is a language invariant, not an optimisation
//! (see `docs/specification/BILINGUAL_RULES.md`).

pub mod keywords;
pub mod lexer;
pub mod token;

pub use lexer::{lex, lex_str, LexOutput};
pub use token::{LanguageMode, Token, TokenKind};
