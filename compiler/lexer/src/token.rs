//! Token definitions.
//!
//! Token kinds are language-mode independent: a French keyword and its English
//! counterpart always produce the same [`TokenKind`]. This invariant is what
//! makes bilingual parity testable.

use ec_diagnostics::{Locale, Span};

/// The declared language mode of a source file (`@lang fr;` or `@lang en;`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageMode {
    French,
    English,
}

impl LanguageMode {
    /// Directive tag: `"fr"` or `"en"`.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::French => "fr",
            Self::English => "en",
        }
    }

    /// Human-readable name used in diagnostics.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::French => "French",
            Self::English => "English",
        }
    }
}

impl From<LanguageMode> for Locale {
    fn from(mode: LanguageMode) -> Self {
        match mode {
            LanguageMode::French => Locale::French,
            LanguageMode::English => Locale::English,
        }
    }
}

/// A token kind produced by the lexer.
///
/// Keyword variants are shared by both language modes; the mode-specific
/// spelling is resolved through the keyword registry (`crate::keywords`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// `@lang fr;` or `@lang en;`
    LanguageDirective(LanguageMode),
    /// `#inclure<path>` / `#include<path>`
    IncludeDirective {
        path: String,
        /// `true` for `"..."` project-local imports, `false` for `<...>`.
        quoted: bool,
    },

    // --- Core keywords (approved) ---
    /// `fonction` / `function`
    Function,
    /// `principal` / `main`
    EntryPoint,
    /// `definir` / `define`
    Define,
    /// `returner` / `return`
    Return,
    /// `afficher` / `display` — console output (ADR-016).
    Display,
    /// `ecrire` / `write` — file writing, reserved and unsupported until
    /// specified (ADR-016). Never console output.
    Write,
    /// `lire` / `read`
    Read,
    /// `fixe` / `const`
    Const,
    /// `convertir` / `convert` — explicit type conversion (ADR-014).
    Convert,

    // --- Primitive type keywords (approved names) ---
    /// `entier` / `integer`
    TypeInteger,
    /// `decimal` / `decimal`
    TypeDecimal,
    /// `double` / `double`
    TypeDouble,
    /// `caractere` / `character`
    TypeCharacter,
    /// `texte` / `string`
    TypeString,
    /// `booleen` / `boolean`
    TypeBoolean,
    /// `vide` / `void`
    TypeVoid,
    /// `octet` / `byte`
    TypeByte,
    /// `court` / `short`
    TypeShort,
    /// `long` / `long`
    TypeLong,

    // --- Literal keywords (approved) ---
    /// `vrai` / `true`
    True,
    /// `faux` / `false`
    False,
    /// `nul` / `null`
    Null,

    // --- Conditional keywords (approved vocabulary, grammar pending) ---
    /// `si` / `if`
    If,
    /// `sinon` / `else`
    Else,
    /// `choisir` / `switch`
    Switch,
    /// `cas` / `case`
    Case,
    /// `defaut` / `default`
    Default,

    // --- Loop keywords (approved vocabulary, grammar pending) ---
    /// `pour` / `for`
    For,
    /// `tantque` / `while`
    While,
    /// `faire` / `do`
    Do,
    /// `arreter` / `break`
    Break,
    /// `suivant` / `continue`
    Continue,
    /// `boucle` / `loop` — simplified range iteration.
    Loop,

    // --- Data structure keywords (approved vocabulary, grammar pending) ---
    /// `structure` / `struct`
    Struct,
    /// `enumeration` / `enum`
    Enum,
    /// `union` / `union`
    Union,
    /// `alias` / `alias`
    Alias,

    // --- Pointer vocabulary (approved) ---
    /// `Pointeur` / `Pointer`
    Pointer,
    /// `PointeurAdresse` / `PointerAddress`
    PointerAddress,
    /// `PointeurValeur` / `PointerValue`
    PointerValue,

    // --- Identifiers and literals ---
    Identifier,
    /// Decimal integer literal; the raw source text is preserved.
    IntegerLiteral {
        text: String,
    },
    /// Decimal floating-point literal; the raw source text is preserved.
    FloatLiteral {
        text: String,
    },
    /// String literal with escapes already decoded.
    StringLiteral {
        value: String,
    },
    /// Character literal with escapes already decoded.
    CharacterLiteral {
        value: char,
    },

    // --- Punctuation ---
    OpenBrace,
    CloseBrace,
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    Semicolon,
    Comma,
    Colon,
    Dot,

    // --- Operators ---
    Assign,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    AndAnd,
    OrOr,
    Bang,
    Amp,
    Pipe,
    Caret,
    Tilde,
    ShiftLeft,
    ShiftRight,
}

/// A token with its source span (byte offsets into the UTF-8 source).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}
