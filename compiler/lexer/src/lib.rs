//! The bilingual lexer for the E Language compiler.
//!
//! The lexer recognises French and English source through two keyword
//! dictionaries in [`keywords`], while producing one shared [`TokenKind`]
//! universe. Bilingual parity is a language invariant, not an optimisation
//! (see `docs/specification/BILINGUAL_RULES.md`).
//!
//! Diagnostics are produced by a single engine and localized per source mode
//! through an internal message catalog. Stable codes never depend on the
//! language.

pub mod keywords;
pub mod lexer;
mod messages;
pub mod token;

pub use keywords::ContextualIdentity;
pub use lexer::{
    decode_source, lex, lex_str, lex_str_with_options, lex_with_options, LexOptions, LexOutput,
};
pub use token::{LanguageMode, Token, TokenKind};
