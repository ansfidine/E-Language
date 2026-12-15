//! The bilingual keyword and vocabulary registry.
//!
//! This table is the single source of truth for approved keyword vocabulary.
//! It also records contextual loop words, compiler intrinsics, ELib Prelude
//! exports, reserved future vocabulary and proposed-but-unapproved features so
//! that no separate dictionary can silently diverge.
//!
//! Invariants enforced by tests:
//!
//! 1. Every entry has exactly one French spelling and one English spelling.
//! 2. Every token-bearing spelling is registered at most once per mode.
//! 3. Token-bearing spellings are matched exactly and case-sensitively.
//! 4. Contextual and Prelude vocabulary is not tokenized as a keyword.
//! 5. Proposed vocabulary is never tokenized or suggested.
//!
//! Case sensitivity (DO009 §30) is absolute: `define`, `Define` and `DEFINE`
//! are distinct spellings; only `define` is the English keyword. The canonical
//! capitalization of pointer vocabulary (`Pointeur`, `Pointer`,
//! `PointeurAdresse`, `PointerAddress`, `PointeurValeur`, `PointerValue`) is
//! preserved.
//!
//! `#inclure` / `#include` and `@lang` are directive syntax handled directly by
//! the lexer, not standalone keywords, and are therefore not in this table.

use crate::token::{LanguageMode, TokenKind};

/// The classification required by Development Order 009 §31.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordClass {
    /// Globally reserved keyword with an implemented or reserved grammar.
    Reserved,
    /// A word with a special meaning only in a designated grammatical context.
    Contextual,
    /// A compiler-provided contextual binding (for example an implicit counter).
    ContextualIdentifier,
    /// A primitive, pointer or aggregate type name.
    PrimitiveType,
    /// A compiler intrinsic.
    CompilerIntrinsic,
    /// An ELib Prelude function; an ordinary library function, not a keyword.
    PreludeFunction,
    /// Reserved for a future feature and rejected until its milestone.
    ReservedFuture,
    /// Proposed but unapproved; must not be tokenized or implemented.
    Proposed,
}

/// Stable internal identities for contextual vocabulary. These are not public
/// keywords and are never tokenized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextualIdentity {
    RangeStart,
    RangeEnd,
    RangeStep,
    ImplicitCounter,
    ExternalDeclaration,
}

/// Where a registry entry is meaningful.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordScope {
    /// Valid anywhere the grammar accepts it.
    Global,
    /// Meaningful only inside a simplified-loop header.
    LoopHeader,
    /// A type position.
    Type,
    /// The automatically imported Prelude scope.
    Prelude,
    /// A future language milestone.
    Future,
}

/// Implementation status for a registry entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordStatus {
    /// Recognized and implemented by the current compiler.
    Implemented,
    /// Approved vocabulary whose grammar is waiting for its milestone/approval.
    ApprovedPendingGrammar,
    /// Reserved and explicitly rejected until its milestone.
    Reserved,
    /// Proposed only; not approved and not tokenized.
    Proposed,
}

/// One bilingual registry entry.
#[derive(Debug, Clone)]
pub struct Keyword {
    /// French spelling, exactly as specified.
    pub french: &'static str,
    /// English spelling, exactly as specified.
    pub english: &'static str,
    /// Token kind when the lexer recognizes the spelling as a keyword.
    /// Contextual, Prelude and proposed vocabulary uses `None`.
    pub token: Option<TokenKind>,
    /// Registry classification.
    pub class: KeywordClass,
    /// Where the entry is meaningful.
    pub scope: KeywordScope,
    /// Implementation status.
    pub status: KeywordStatus,
    /// Milestone or order that introduced the entry.
    pub milestone: &'static str,
    /// Identifier-conflict or capitalization note.
    pub conflicts: &'static str,
    /// Internal identity for contextual vocabulary.
    pub contextual: Option<ContextualIdentity>,
}

impl Keyword {
    /// Spelling for the active language mode.
    pub fn spelling(&self, mode: LanguageMode) -> &'static str {
        match mode {
            LanguageMode::French => self.french,
            LanguageMode::English => self.english,
        }
    }
}

macro_rules! reserved {
    ($fr:expr, $en:expr, $kind:expr, $milestone:expr, $conflicts:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: Some($kind),
            class: KeywordClass::Reserved,
            scope: KeywordScope::Global,
            status: KeywordStatus::Implemented,
            milestone: $milestone,
            conflicts: $conflicts,
            contextual: None,
        }
    };
}

macro_rules! reserved_future {
    ($fr:expr, $en:expr, $kind:expr, $milestone:expr, $conflicts:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: Some($kind),
            class: KeywordClass::ReservedFuture,
            scope: KeywordScope::Global,
            status: KeywordStatus::Reserved,
            milestone: $milestone,
            conflicts: $conflicts,
            contextual: None,
        }
    };
}

macro_rules! primitive {
    ($fr:expr, $en:expr, $kind:expr, $milestone:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: Some($kind),
            class: KeywordClass::PrimitiveType,
            scope: KeywordScope::Type,
            status: KeywordStatus::Implemented,
            milestone: $milestone,
            conflicts:
                "type names are reserved; differently-cased spellings are ordinary identifiers",
            contextual: None,
        }
    };
}

macro_rules! intrinsic {
    ($fr:expr, $en:expr, $kind:expr, $milestone:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: Some($kind),
            class: KeywordClass::CompilerIntrinsic,
            scope: KeywordScope::Global,
            status: KeywordStatus::Implemented,
            milestone: $milestone,
            conflicts: "exact capitalization is required; lower-case variants are identifiers",
            contextual: None,
        }
    };
}

macro_rules! contextual {
    ($identity:ident, $fr:expr, $en:expr, $milestone:expr, $conflicts:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: None,
            class: KeywordClass::Contextual,
            scope: KeywordScope::LoopHeader,
            status: KeywordStatus::Implemented,
            milestone: $milestone,
            conflicts: $conflicts,
            contextual: Some(ContextualIdentity::$identity),
        }
    };
}

macro_rules! contextual_global {
    ($identity:ident, $fr:expr, $en:expr, $milestone:expr, $conflicts:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: None,
            class: KeywordClass::Contextual,
            scope: KeywordScope::Global,
            status: KeywordStatus::Implemented,
            milestone: $milestone,
            conflicts: $conflicts,
            contextual: Some(ContextualIdentity::$identity),
        }
    };
}

macro_rules! contextual_identifier {
    ($identity:ident, $fr:expr, $en:expr, $milestone:expr, $conflicts:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: None,
            class: KeywordClass::ContextualIdentifier,
            scope: KeywordScope::LoopHeader,
            status: KeywordStatus::Implemented,
            milestone: $milestone,
            conflicts: $conflicts,
            contextual: Some(ContextualIdentity::$identity),
        }
    };
}

macro_rules! prelude {
    ($fr:expr, $en:expr, $milestone:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: None,
            class: KeywordClass::PreludeFunction,
            scope: KeywordScope::Prelude,
            status: KeywordStatus::Implemented,
            milestone: $milestone,
            conflicts: "ordinary Prelude function; may be shadowed by an ordinary declaration",
            contextual: None,
        }
    };
}

macro_rules! proposed {
    ($fr:expr, $en:expr, $milestone:expr, $conflicts:expr) => {
        Keyword {
            french: $fr,
            english: $en,
            token: None,
            class: KeywordClass::Proposed,
            scope: KeywordScope::Future,
            status: KeywordStatus::Proposed,
            milestone: $milestone,
            conflicts: $conflicts,
            contextual: None,
        }
    };
}

/// The complete centralized vocabulary registry.
///
/// Entries with `token: Some(...)` are recognized case-sensitively by the
/// lexer. Entries with `token: None` are contextual, library, future or
/// proposed vocabulary and remain ordinary identifiers at the lexical level.
pub const REGISTRY: &[Keyword] = &[
    // --- Core reserved keywords -----------------------------------------
    reserved!(
        "fonction",
        "function",
        TokenKind::Function,
        "M03",
        "function names remain case-sensitive identifiers"
    ),
    contextual_global!(
        ExternalDeclaration,
        "externe",
        "extern",
        "DO024",
        "contextual only at top-level before a C ABI string; `externe`/`extern` remain ordinary identifiers elsewhere"
    ),
    reserved!(
        "principal",
        "main",
        TokenKind::EntryPoint,
        "M03",
        "`Main`/`Principal` are ordinary identifiers"
    ),
    reserved!(
        "definir",
        "define",
        TokenKind::Define,
        "M03",
        "`Definir`/`Define` are not keywords"
    ),
    reserved!(
        "returner",
        "return",
        TokenKind::Return,
        "M03",
        "preserve the exact French spelling `returner`"
    ),
    reserved!(
        "afficher",
        "display",
        TokenKind::Display,
        "M03/M03.1",
        "console output only; not a function name"
    ),
    reserved!(
        "convertir",
        "convert",
        TokenKind::Convert,
        "M04.2",
        "`Convert`/`Convertir` are not keywords"
    ),
    // --- Primitive and pointer type names --------------------------------
    primitive!("entier", "integer", TokenKind::TypeInteger, "M04.2"),
    primitive!("decimal", "decimal", TokenKind::TypeDecimal, "M04.2"),
    primitive!("double", "double", TokenKind::TypeDouble, "M04.2"),
    primitive!("caractere", "character", TokenKind::TypeCharacter, "M04.2"),
    primitive!("texte", "string", TokenKind::TypeString, "M04.2"),
    primitive!("booleen", "boolean", TokenKind::TypeBoolean, "M04.2"),
    primitive!("vide", "void", TokenKind::TypeVoid, "M04.2"),
    primitive!("octet", "byte", TokenKind::TypeByte, "M04.2"),
    primitive!("court", "short", TokenKind::TypeShort, "M04.2"),
    primitive!("long", "long", TokenKind::TypeLong, "M04.2"),
    primitive!("Pointeur", "Pointer", TokenKind::Pointer, "M04.2"),
    // --- Literals --------------------------------------------------------
    reserved!(
        "vrai",
        "true",
        TokenKind::True,
        "M04.2",
        "`True` is an ordinary identifier"
    ),
    reserved!(
        "faux",
        "false",
        TokenKind::False,
        "M04.2",
        "`False` is an ordinary identifier"
    ),
    reserved!(
        "nul",
        "null",
        TokenKind::Null,
        "DO012",
        "`Null`, `NUL` and `Nul` are ordinary identifiers"
    ),
    // --- Conditionals ----------------------------------------------------
    reserved!(
        "si",
        "if",
        TokenKind::If,
        "M06",
        "`If` is an ordinary identifier and a valid variable name"
    ),
    reserved!(
        "sinon",
        "else",
        TokenKind::Else,
        "M06",
        "`Else` is an ordinary identifier"
    ),
    reserved_future!(
        "choisir",
        "switch",
        TokenKind::Switch,
        "M06+",
        "reserved for the deferred switch feature"
    ),
    reserved_future!(
        "cas",
        "case",
        TokenKind::Case,
        "M06+",
        "reserved for the deferred switch feature"
    ),
    reserved_future!(
        "defaut",
        "default",
        TokenKind::Default,
        "M06+",
        "reserved for the deferred switch feature"
    ),
    // --- Traditional loops ----------------------------------------------
    reserved!(
        "pour",
        "for",
        TokenKind::For,
        "M06",
        "`For` is an ordinary identifier"
    ),
    reserved!(
        "tantque",
        "while",
        TokenKind::While,
        "M06",
        "`While` is an ordinary identifier"
    ),
    reserved!(
        "faire",
        "do",
        TokenKind::Do,
        "M06",
        "`Do` is an ordinary identifier"
    ),
    reserved!(
        "arreter",
        "break",
        TokenKind::Break,
        "M06",
        "`Break` is an ordinary identifier"
    ),
    reserved!(
        "suivant",
        "continue",
        TokenKind::Continue,
        "M06",
        "`Continue` is an ordinary identifier"
    ),
    // --- Logical operators ----------------------------------------------
    reserved!(
        "et",
        "and",
        TokenKind::AndAnd,
        "DO007",
        "shares `&&`; case-sensitive"
    ),
    reserved!(
        "ou",
        "or",
        TokenKind::OrOr,
        "DO007",
        "shares `||`; case-sensitive"
    ),
    reserved!(
        "non",
        "not",
        TokenKind::Bang,
        "DO007",
        "shares `!`; case-sensitive"
    ),
    // --- Structures and future data structures ---------------------------
    reserved!(
        "structure",
        "struct",
        TokenKind::Struct,
        "M07",
        "`Structure`/`Struct` are ordinary identifiers"
    ),
    reserved_future!(
        "enumeration",
        "enum",
        TokenKind::Enum,
        "M09",
        "reserved; grammar deferred"
    ),
    reserved_future!(
        "union",
        "union",
        TokenKind::Union,
        "M09",
        "reserved; grammar deferred"
    ),
    reserved_future!(
        "alias",
        "alias",
        TokenKind::Alias,
        "M09",
        "reserved; grammar deferred"
    ),
    // --- Compiler intrinsics --------------------------------------------
    intrinsic!(
        "PointeurAdresse",
        "PointerAddress",
        TokenKind::PointerAddress,
        "M04.2"
    ),
    intrinsic!(
        "PointeurValeur",
        "PointerValue",
        TokenKind::PointerValue,
        "M04.2"
    ),
    // --- Reserved file/input/constant vocabulary -------------------------
    reserved_future!(
        "ecrire",
        "write",
        TokenKind::Write,
        "OQ-27",
        "not console output; reserved for file writing"
    ),
    reserved_future!(
        "lire",
        "read",
        TokenKind::Read,
        "OQ-08",
        "reserved for input"
    ),
    reserved_future!(
        "fixe",
        "const",
        TokenKind::Const,
        "OQ-07",
        "reserved for constants"
    ),
    // --- Simplified loop vocabulary (DO009) ------------------------------
    reserved!(
        "boucle",
        "loop",
        TokenKind::Loop,
        "DO009",
        "`Boucle`/`Loop` remain ordinary identifiers"
    ),
    contextual!(
        RangeStart,
        "de",
        "from",
        "DO009",
        "ordinary identifier outside a simplified-loop header"
    ),
    contextual!(
        RangeEnd,
        "a",
        "to",
        "DO009",
        "MUST remain available as an ordinary identifier"
    ),
    contextual!(
        RangeStep,
        "pas",
        "step",
        "DO009",
        "ordinary identifier outside a simplified-loop header"
    ),
    contextual_identifier!(
        ImplicitCounter,
        "compter",
        "counter",
        "DO009",
        "ordinary identifier outside automatic loops; implicitly shadowed inside them"
    ),
    // --- ELib Prelude exports (ordinary functions, not keywords) ---------
    prelude!("addition", "addition", "M05"),
    prelude!("soustraction", "subtraction", "M05"),
    prelude!("multiplication", "multiplication", "M05"),
    prelude!("division", "division", "M05"),
    prelude!("modulo", "modulo", "M05"),
    // --- Proposed OOP vocabulary (v2.0; NOT registered) -----------------
    proposed!(
        "modele",
        "blueprint",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "nouveau",
        "new",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "constructeur",
        "constructor",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "destructeur",
        "destructor",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "ceci",
        "this",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "public",
        "public",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "prive",
        "private",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "protege",
        "protected",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "herite",
        "extends",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "interface",
        "interface",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "abstrait",
        "abstract",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "virtuel",
        "virtual",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "redefinir",
        "override",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    proposed!(
        "statique",
        "static",
        "v2.0",
        "proposed; ordinary identifiers until approved"
    ),
    // --- Proposed memory vocabulary (Phase 4; NOT registered) -----------
    proposed!(
        "MemoireAllouer",
        "MemoryAllocate",
        "Phase 4",
        "proposed intrinsic; ordinary identifier until approved"
    ),
    proposed!(
        "MemoireReallouer",
        "MemoryReallocate",
        "Phase 4",
        "proposed intrinsic; ordinary identifier until approved"
    ),
    proposed!(
        "MemoireLiberer",
        "MemoryFree",
        "Phase 4",
        "proposed intrinsic; ordinary identifier until approved"
    ),
    proposed!(
        "MemoireTaille",
        "MemorySize",
        "Phase 4",
        "proposed intrinsic; ordinary identifier until approved"
    ),
    proposed!(
        "MemoireCopier",
        "MemoryCopy",
        "Phase 4",
        "proposed intrinsic; ordinary identifier until approved"
    ),
    proposed!(
        "MemoireDeplacer",
        "MemoryMove",
        "Phase 4",
        "proposed intrinsic; ordinary identifier until approved"
    ),
    proposed!(
        "MemoireRemplir",
        "MemoryFill",
        "Phase 4",
        "proposed intrinsic; ordinary identifier until approved"
    ),
];

/// Look up an exact, case-sensitive keyword spelling for the given mode.
pub fn lookup(mode: LanguageMode, word: &str) -> Option<TokenKind> {
    REGISTRY.iter().find_map(|keyword| {
        let token = keyword.token.as_ref()?;
        (keyword.spelling(mode) == word).then(|| token.clone())
    })
}

/// The spelling of a token kind in the given mode (for tooling and tests).
pub fn spelling(mode: LanguageMode, kind: &TokenKind) -> Option<&'static str> {
    REGISTRY
        .iter()
        .find_map(|keyword| (keyword.token.as_ref() == Some(kind)).then(|| keyword.spelling(mode)))
}

/// Exact spelling of a contextual internal identity in the active mode.
pub fn contextual_spelling(
    mode: LanguageMode,
    identity: ContextualIdentity,
) -> Option<&'static str> {
    REGISTRY
        .iter()
        .find_map(|keyword| (keyword.contextual == Some(identity)).then(|| keyword.spelling(mode)))
}

/// All registry entries that the lexer tokenizes.
pub fn token_entries() -> impl Iterator<Item = &'static Keyword> {
    REGISTRY.iter().filter(|keyword| keyword.token.is_some())
}

/// Suggest the officially specified spelling when `word` differs only by
/// capitalization from an implemented or reserved keyword in `mode`.
///
/// Proposed, unimplemented and contextual-identifier vocabulary is excluded so
/// that legitimate identifiers are never rejected or rewritten.
pub fn case_variant(mode: LanguageMode, word: &str) -> Option<&'static str> {
    REGISTRY.iter().find_map(|keyword| {
        if matches!(
            keyword.class,
            KeywordClass::Proposed | KeywordClass::Contextual | KeywordClass::ContextualIdentifier
        ) || matches!(
            keyword.status,
            KeywordStatus::Proposed | KeywordStatus::ApprovedPendingGrammar
        ) {
            return None;
        }
        let spelling = keyword.spelling(mode);
        (spelling != word && spelling.eq_ignore_ascii_case(word)).then_some(spelling)
    })
}

/// Suggest the officially specified spelling when an unknown type name differs
/// only by capitalization from an implemented type keyword.
pub fn type_case_variant(mode: LanguageMode, word: &str) -> Option<&'static str> {
    REGISTRY.iter().find_map(|keyword| {
        if keyword.class != KeywordClass::PrimitiveType
            || keyword.status != KeywordStatus::Implemented
        {
            return None;
        }
        let spelling = keyword.spelling(mode);
        (spelling != word && spelling.eq_ignore_ascii_case(word)).then_some(spelling)
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{
        case_variant, lookup, spelling, token_entries, type_case_variant, KeywordClass,
        KeywordStatus, REGISTRY,
    };
    use crate::token::{LanguageMode, TokenKind};

    fn token_registry() -> Vec<&'static super::Keyword> {
        token_entries().collect()
    }

    #[test]
    fn every_token_entry_has_both_spellings_with_identical_kind() {
        for keyword in token_entries() {
            assert!(!keyword.french.is_empty());
            assert!(!keyword.english.is_empty());
            assert_eq!(
                lookup(LanguageMode::French, keyword.french),
                keyword.token.clone(),
                "French spelling `{}` does not map back to its kind",
                keyword.french
            );
            assert_eq!(
                lookup(LanguageMode::English, keyword.english),
                keyword.token.clone(),
                "English spelling `{}` does not map back to its kind",
                keyword.english
            );
        }
    }

    #[test]
    fn french_spellings_are_unique() {
        let mut seen = HashSet::new();
        for keyword in REGISTRY {
            assert!(
                seen.insert(keyword.french),
                "duplicate French spelling `{}`",
                keyword.french
            );
        }
    }

    #[test]
    fn english_spellings_are_unique() {
        let mut seen = HashSet::new();
        for keyword in REGISTRY {
            assert!(
                seen.insert(keyword.english),
                "duplicate English spelling `{}`",
                keyword.english
            );
        }
    }

    #[test]
    fn lookup_is_mode_specific_and_case_sensitive() {
        assert_eq!(lookup(LanguageMode::English, "fonction"), None);
        assert_eq!(lookup(LanguageMode::French, "function"), None);
        assert_eq!(
            lookup(LanguageMode::French, "definir"),
            Some(TokenKind::Define)
        );
        assert_eq!(
            lookup(LanguageMode::English, "define"),
            Some(TokenKind::Define)
        );
        for variant in ["Define", "DEFINE", "Definir", "DEFINIR", "DefIne"] {
            assert_eq!(lookup(LanguageMode::English, variant), None, "{variant}");
            assert_eq!(lookup(LanguageMode::French, variant), None, "{variant}");
        }
        for variant in ["POINTEUR", "pointeur"] {
            assert_eq!(lookup(LanguageMode::French, variant), None, "{variant}");
        }
        assert_eq!(
            lookup(LanguageMode::French, "Pointeur"),
            Some(TokenKind::Pointer)
        );
        assert_eq!(
            lookup(LanguageMode::English, "Pointer"),
            Some(TokenKind::Pointer)
        );
    }

    #[test]
    fn simplified_loop_keywords_are_reserved_and_case_sensitive() {
        assert_eq!(
            lookup(LanguageMode::French, "boucle"),
            Some(TokenKind::Loop)
        );
        assert_eq!(lookup(LanguageMode::English, "loop"), Some(TokenKind::Loop));
        for variant in ["Boucle", "BOUCLE", "Loop", "LOOP"] {
            assert_eq!(lookup(LanguageMode::French, variant), None, "{variant}");
            assert_eq!(lookup(LanguageMode::English, variant), None, "{variant}");
        }
    }

    #[test]
    fn integer_is_the_english_memory_type_name() {
        assert!(lookup(LanguageMode::English, "int").is_none());
        assert_eq!(
            lookup(LanguageMode::English, "integer"),
            Some(TokenKind::TypeInteger)
        );
    }

    #[test]
    fn pending_and_deferred_vocabulary_is_not_tokenized() {
        for word in [
            "modele",
            "blueprint",
            "classe",
            "class",
            "de",
            "from",
            "a",
            "to",
            "pas",
            "step",
            "compter",
            "counter",
        ] {
            assert_eq!(lookup(LanguageMode::French, word), None, "{word}");
            assert_eq!(lookup(LanguageMode::English, word), None, "{word}");
        }
    }

    #[test]
    fn registry_contains_43_token_keywords() {
        assert_eq!(token_registry().len(), 43);
        assert_eq!(
            token_registry()
                .iter()
                .filter(|keyword| keyword.class == KeywordClass::Reserved)
                .count(),
            21
        );
        assert_eq!(
            token_registry()
                .iter()
                .filter(|keyword| keyword.class == KeywordClass::PrimitiveType)
                .count(),
            11
        );
        assert_eq!(
            token_registry()
                .iter()
                .filter(|keyword| keyword.class == KeywordClass::CompilerIntrinsic)
                .count(),
            2
        );
        assert_eq!(
            token_registry()
                .iter()
                .filter(|keyword| keyword.class == KeywordClass::ReservedFuture)
                .count(),
            9
        );
    }

    #[test]
    fn every_registry_entry_has_complete_metadata() {
        for keyword in REGISTRY {
            assert!(!keyword.french.is_empty());
            assert!(!keyword.english.is_empty());
            assert!(!keyword.milestone.is_empty());
            assert!(!keyword.conflicts.is_empty());
            if keyword.class == KeywordClass::Proposed {
                assert_eq!(keyword.status, KeywordStatus::Proposed);
                assert!(keyword.token.is_none());
            }
            if keyword.class == KeywordClass::PreludeFunction {
                assert!(keyword.token.is_none());
                assert_eq!(keyword.status, KeywordStatus::Implemented);
            }
            if keyword.class == KeywordClass::Contextual
                || keyword.class == KeywordClass::ContextualIdentifier
            {
                assert!(keyword.token.is_none());
                assert!(keyword.contextual.is_some());
            } else {
                assert!(keyword.contextual.is_none());
            }
        }
    }

    #[test]
    fn textual_logical_operators_share_symbolic_token_kinds() {
        assert_eq!(lookup(LanguageMode::French, "et"), Some(TokenKind::AndAnd));
        assert_eq!(
            lookup(LanguageMode::English, "and"),
            Some(TokenKind::AndAnd)
        );
        assert_eq!(lookup(LanguageMode::French, "ou"), Some(TokenKind::OrOr));
        assert_eq!(lookup(LanguageMode::English, "or"), Some(TokenKind::OrOr));
        assert_eq!(lookup(LanguageMode::French, "non"), Some(TokenKind::Bang));
        assert_eq!(lookup(LanguageMode::English, "not"), Some(TokenKind::Bang));
    }

    #[test]
    fn conversion_keywords_are_bilingual() {
        assert_eq!(
            lookup(LanguageMode::French, "convertir"),
            Some(TokenKind::Convert)
        );
        assert_eq!(
            lookup(LanguageMode::English, "convert"),
            Some(TokenKind::Convert)
        );
        assert_eq!(lookup(LanguageMode::French, "convert"), None);
        assert_eq!(lookup(LanguageMode::English, "convertir"), None);
    }

    #[test]
    fn display_and_file_write_are_distinct_keywords() {
        assert_eq!(
            lookup(LanguageMode::French, "afficher"),
            Some(TokenKind::Display)
        );
        assert_eq!(
            lookup(LanguageMode::English, "display"),
            Some(TokenKind::Display)
        );
        assert_eq!(
            lookup(LanguageMode::French, "ecrire"),
            Some(TokenKind::Write)
        );
        assert_eq!(
            lookup(LanguageMode::English, "write"),
            Some(TokenKind::Write)
        );
        assert_ne!(TokenKind::Display, TokenKind::Write);
    }

    #[test]
    fn prelude_functions_are_not_keywords() {
        for word in [
            "addition",
            "soustraction",
            "subtraction",
            "multiplication",
            "division",
            "modulo",
        ] {
            assert_eq!(lookup(LanguageMode::French, word), None, "{word}");
            assert_eq!(lookup(LanguageMode::English, word), None, "{word}");
        }
    }

    #[test]
    fn spelling_round_trips() {
        for keyword in token_entries() {
            let kind = keyword.token.as_ref().expect("token entry");
            assert_eq!(spelling(LanguageMode::French, kind), Some(keyword.french));
            assert_eq!(spelling(LanguageMode::English, kind), Some(keyword.english));
        }
    }

    #[test]
    fn every_keyword_variant_of_different_case_is_an_identifier() {
        for keyword in token_entries() {
            for mode in [LanguageMode::French, LanguageMode::English] {
                let spelling = keyword.spelling(mode);
                for variant in [spelling.to_lowercase(), spelling.to_uppercase()] {
                    if variant != spelling {
                        assert_eq!(
                            lookup(mode, &variant),
                            None,
                            "`{variant}` must not be a keyword in {mode:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn contextual_identities_resolve_to_exact_spellings() {
        use super::{contextual_spelling, ContextualIdentity};
        assert_eq!(
            contextual_spelling(LanguageMode::French, ContextualIdentity::RangeStart),
            Some("de")
        );
        assert_eq!(
            contextual_spelling(LanguageMode::English, ContextualIdentity::RangeStart),
            Some("from")
        );
        assert_eq!(
            contextual_spelling(LanguageMode::French, ContextualIdentity::RangeEnd),
            Some("a")
        );
        assert_eq!(
            contextual_spelling(LanguageMode::English, ContextualIdentity::RangeEnd),
            Some("to")
        );
        assert_eq!(
            contextual_spelling(LanguageMode::French, ContextualIdentity::RangeStep),
            Some("pas")
        );
        assert_eq!(
            contextual_spelling(LanguageMode::English, ContextualIdentity::RangeStep),
            Some("step")
        );
        assert_eq!(
            contextual_spelling(LanguageMode::French, ContextualIdentity::ImplicitCounter),
            Some("compter")
        );
        assert_eq!(
            contextual_spelling(LanguageMode::English, ContextualIdentity::ImplicitCounter),
            Some("counter")
        );
    }

    #[test]
    fn case_variants_are_detected_without_touching_identifiers() {
        assert_eq!(
            case_variant(LanguageMode::English, "Define"),
            Some("define")
        );
        assert_eq!(case_variant(LanguageMode::English, "Null"), Some("null"));
        assert_eq!(
            case_variant(LanguageMode::French, "Definir"),
            Some("definir")
        );
        assert_eq!(
            case_variant(LanguageMode::English, "Pointer"),
            None,
            "exact capitalization is not a variant"
        );
        assert_eq!(
            case_variant(LanguageMode::English, "pointer"),
            Some("Pointer")
        );
        assert_eq!(case_variant(LanguageMode::English, "Counter"), None);
        assert_eq!(case_variant(LanguageMode::English, "Class"), None);
        assert_eq!(
            type_case_variant(LanguageMode::English, "Integer"),
            Some("integer")
        );
        assert_eq!(
            type_case_variant(LanguageMode::French, "Entier"),
            Some("entier")
        );
        assert_eq!(type_case_variant(LanguageMode::English, "integer"), None);
        assert_eq!(type_case_variant(LanguageMode::English, "MyType"), None);
    }
}
