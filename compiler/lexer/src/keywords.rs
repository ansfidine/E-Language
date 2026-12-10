//! The bilingual keyword registry.
//!
//! This table is the single source of truth for approved keyword vocabulary.
//! Invariants enforced by tests:
//!
//! 1. Every entry has exactly one French spelling and one English spelling.
//! 2. Both spellings map to the same [`TokenKind`].
//! 3. No spelling is registered twice within one mode.
//!
//! Statuses are documented in `docs/specification/KEYWORDS.md`:
//!
//! - Approved vocabulary is registered here.
//! - Textual logical operators (`et`/`and`, `ou`/`or`, `non`/`not`) are
//!   registered by Development Order 007 and map to the same token kinds as
//!   `&&`, `||` and `!`.
//! - OOP vocabulary (`modele`/`blueprint`, …) is deferred to the v2.0
//!   milestone and is **not** registered.
//! - Memory intrinsics (`MemoireAllouer`, …) are proposed for a later phase and
//!   are **not** registered.
//!
//! `#inclure` / `#include` are directive syntax handled directly by the lexer,
//! not standalone keywords, and are therefore not in this table.

use crate::token::{LanguageMode, TokenKind};

/// One bilingual keyword entry.
#[derive(Debug)]
pub struct Keyword {
    /// French spelling (used in `@lang fr;` files).
    pub french: &'static str,
    /// English spelling (used in `@lang en;` files).
    pub english: &'static str,
    /// Mode-independent token kind.
    pub kind: TokenKind,
}

/// All approved keywords, in blueprint order.
pub const KEYWORDS: &[Keyword] = &[
    // Core keywords.
    Keyword {
        french: "fonction",
        english: "function",
        kind: TokenKind::Function,
    },
    Keyword {
        french: "principal",
        english: "main",
        kind: TokenKind::EntryPoint,
    },
    Keyword {
        french: "definir",
        english: "define",
        kind: TokenKind::Define,
    },
    Keyword {
        french: "returner",
        english: "return",
        kind: TokenKind::Return,
    },
    Keyword {
        french: "afficher",
        english: "display",
        kind: TokenKind::Display,
    },
    Keyword {
        french: "ecrire",
        english: "write",
        kind: TokenKind::Write,
    },
    Keyword {
        french: "lire",
        english: "read",
        kind: TokenKind::Read,
    },
    Keyword {
        french: "fixe",
        english: "const",
        kind: TokenKind::Const,
    },
    Keyword {
        french: "convertir",
        english: "convert",
        kind: TokenKind::Convert,
    },
    // Primitive types.
    Keyword {
        french: "entier",
        english: "integer",
        kind: TokenKind::TypeInteger,
    },
    Keyword {
        french: "decimal",
        english: "decimal",
        kind: TokenKind::TypeDecimal,
    },
    Keyword {
        french: "double",
        english: "double",
        kind: TokenKind::TypeDouble,
    },
    Keyword {
        french: "caractere",
        english: "character",
        kind: TokenKind::TypeCharacter,
    },
    Keyword {
        french: "texte",
        english: "string",
        kind: TokenKind::TypeString,
    },
    Keyword {
        french: "booleen",
        english: "boolean",
        kind: TokenKind::TypeBoolean,
    },
    Keyword {
        french: "vide",
        english: "void",
        kind: TokenKind::TypeVoid,
    },
    Keyword {
        french: "octet",
        english: "byte",
        kind: TokenKind::TypeByte,
    },
    Keyword {
        french: "court",
        english: "short",
        kind: TokenKind::TypeShort,
    },
    Keyword {
        french: "long",
        english: "long",
        kind: TokenKind::TypeLong,
    },
    // Literal keywords.
    Keyword {
        french: "vrai",
        english: "true",
        kind: TokenKind::True,
    },
    Keyword {
        french: "faux",
        english: "false",
        kind: TokenKind::False,
    },
    Keyword {
        french: "nul",
        english: "null",
        kind: TokenKind::Null,
    },
    // Conditionals.
    Keyword {
        french: "si",
        english: "if",
        kind: TokenKind::If,
    },
    Keyword {
        french: "sinon",
        english: "else",
        kind: TokenKind::Else,
    },
    Keyword {
        french: "choisir",
        english: "switch",
        kind: TokenKind::Switch,
    },
    Keyword {
        french: "cas",
        english: "case",
        kind: TokenKind::Case,
    },
    Keyword {
        french: "defaut",
        english: "default",
        kind: TokenKind::Default,
    },
    // Loops.
    Keyword {
        french: "pour",
        english: "for",
        kind: TokenKind::For,
    },
    Keyword {
        french: "tantque",
        english: "while",
        kind: TokenKind::While,
    },
    Keyword {
        french: "faire",
        english: "do",
        kind: TokenKind::Do,
    },
    Keyword {
        french: "arreter",
        english: "break",
        kind: TokenKind::Break,
    },
    Keyword {
        french: "suivant",
        english: "continue",
        kind: TokenKind::Continue,
    },
    // Logical operators (DO007): named and symbolic forms share token kinds.
    Keyword {
        french: "et",
        english: "and",
        kind: TokenKind::AndAnd,
    },
    Keyword {
        french: "ou",
        english: "or",
        kind: TokenKind::OrOr,
    },
    Keyword {
        french: "non",
        english: "not",
        kind: TokenKind::Bang,
    },
    // Data structures.
    Keyword {
        french: "structure",
        english: "struct",
        kind: TokenKind::Struct,
    },
    Keyword {
        french: "enumeration",
        english: "enum",
        kind: TokenKind::Enum,
    },
    Keyword {
        french: "union",
        english: "union",
        kind: TokenKind::Union,
    },
    Keyword {
        french: "alias",
        english: "alias",
        kind: TokenKind::Alias,
    },
    // Pointers.
    Keyword {
        french: "Pointeur",
        english: "Pointer",
        kind: TokenKind::Pointer,
    },
    Keyword {
        french: "PointeurAdresse",
        english: "PointerAddress",
        kind: TokenKind::PointerAddress,
    },
    Keyword {
        french: "PointeurValeur",
        english: "PointerValue",
        kind: TokenKind::PointerValue,
    },
];

/// Look up a keyword spelling for the given mode.
pub fn lookup(mode: LanguageMode, word: &str) -> Option<TokenKind> {
    KEYWORDS
        .iter()
        .find(|keyword| match mode {
            LanguageMode::French => keyword.french == word,
            LanguageMode::English => keyword.english == word,
        })
        .map(|keyword| keyword.kind.clone())
}

/// The spelling of a keyword kind in the given mode (for tooling and tests).
pub fn spelling(mode: LanguageMode, kind: &TokenKind) -> Option<&'static str> {
    KEYWORDS
        .iter()
        .find(|keyword| &keyword.kind == kind)
        .map(|keyword| match mode {
            LanguageMode::French => keyword.french,
            LanguageMode::English => keyword.english,
        })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{lookup, spelling, KEYWORDS};
    use crate::token::{LanguageMode, TokenKind};

    #[test]
    fn every_keyword_has_both_spellings_with_identical_kind() {
        for keyword in KEYWORDS {
            assert!(!keyword.french.is_empty());
            assert!(!keyword.english.is_empty());
            assert_eq!(
                lookup(LanguageMode::French, keyword.french),
                Some(keyword.kind.clone()),
                "French spelling `{}` does not map back to its kind",
                keyword.french
            );
            assert_eq!(
                lookup(LanguageMode::English, keyword.english),
                Some(keyword.kind.clone()),
                "English spelling `{}` does not map back to its kind",
                keyword.english
            );
        }
    }

    #[test]
    fn french_spellings_are_unique() {
        let mut seen = HashSet::new();
        for keyword in KEYWORDS {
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
        for keyword in KEYWORDS {
            assert!(
                seen.insert(keyword.english),
                "duplicate English spelling `{}`",
                keyword.english
            );
        }
    }

    #[test]
    fn lookup_is_mode_specific() {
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
    fn pending_and_deferred_vocabulary_is_not_registered() {
        // OOP vocabulary: deferred to v2.0.
        for word in ["modele", "blueprint", "classe", "class"] {
            assert_eq!(lookup(LanguageMode::French, word), None, "{word}");
            assert_eq!(lookup(LanguageMode::English, word), None, "{word}");
        }
    }

    #[test]
    fn registry_contains_42_approved_keywords() {
        // M04.2 added conversion syntax. DO007 adds the three textual logical
        // operators. 8 core + 1 conversion + 10 types + 3 literals
        // + 5 conditionals + 5 loops + 3 logical + 4 structures
        // + 3 pointer keywords.
        assert_eq!(KEYWORDS.len(), 42);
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
        // ADR-017/018/019: named arithmetic functions come from ELib Prelude and
        // must never be registered as reserved keywords.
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
        for keyword in KEYWORDS {
            assert_eq!(
                spelling(LanguageMode::French, &keyword.kind),
                Some(keyword.french)
            );
            assert_eq!(
                spelling(LanguageMode::English, &keyword.kind),
                Some(keyword.english)
            );
        }
    }
}
