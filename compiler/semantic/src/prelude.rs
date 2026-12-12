//! Approved ELib Prelude exports (ADR-017/018/019) and metadata validation.
//!
//! The table is export **metadata**, not arithmetic implementations. The E
//! source lives in `elib/prelude/arithmetic.e`; M04.2 injects declarations into
//! a dedicated prelude scope, exposing only the active language's public name.
//! M05 compiles the actual source implementation.

use std::collections::HashSet;

use ec_ast as ast;
use ec_lexer::{keywords, LanguageMode};
use ec_types::Primitive;

/// One bilingual Prelude export.
#[derive(Debug, Clone, Copy)]
pub struct PreludeExport {
    /// Canonical internal identity, not a valid EC identifier (contains dots).
    pub canonical: &'static str,
    /// French public name and source implementation name.
    pub french: &'static str,
    /// English public name.
    pub english: &'static str,
    /// Parameter types (integer-only initial subset).
    pub params: [Primitive; 2],
    /// Return type.
    pub return_type: Primitive,
}

/// The approved initial integer Prelude.
pub const PRELUDE_EXPORTS: &[PreludeExport] = &[
    PreludeExport {
        canonical: "elib.prelude.addition",
        french: "addition",
        english: "addition",
        params: [Primitive::Integer, Primitive::Integer],
        return_type: Primitive::Integer,
    },
    PreludeExport {
        canonical: "elib.prelude.subtraction",
        french: "soustraction",
        english: "subtraction",
        params: [Primitive::Integer, Primitive::Integer],
        return_type: Primitive::Integer,
    },
    PreludeExport {
        canonical: "elib.prelude.multiplication",
        french: "multiplication",
        english: "multiplication",
        params: [Primitive::Integer, Primitive::Integer],
        return_type: Primitive::Integer,
    },
    PreludeExport {
        canonical: "elib.prelude.division",
        french: "division",
        english: "division",
        params: [Primitive::Integer, Primitive::Integer],
        return_type: Primitive::Integer,
    },
    PreludeExport {
        canonical: "elib.prelude.modulo",
        french: "modulo",
        english: "modulo",
        params: [Primitive::Integer, Primitive::Integer],
        return_type: Primitive::Integer,
    },
];

/// Parse and validate the actual Prelude source against the metadata table.
///
/// Returns a deterministic error (used by the CLI as a compiler-initialization
/// failure) when metadata is stale or inconsistent.
pub fn validate_prelude() -> Result<(), String> {
    let source = include_str!("../../../elib/prelude/arithmetic.e");
    let lexed = ec_lexer::lex_str(source);
    if lexed.diagnostics.has_errors() {
        return Err(format!(
            "Prelude source has lexical errors: {:?}",
            lexed.diagnostics
        ));
    }
    let parsed = ec_parser::parse(
        source,
        lexed.tokens,
        lexed.mode,
        ec_diagnostics::Locale::English,
    );
    if parsed.diagnostics.has_errors() {
        return Err(format!(
            "Prelude source has syntax errors: {:?}",
            parsed.diagnostics
        ));
    }
    validate_exports(PRELUDE_EXPORTS, &parsed.program)
}

fn validate_exports(exports: &[PreludeExport], program: &ast::Program) -> Result<(), String> {
    let mut canonicals = HashSet::new();
    let mut french_names = HashSet::new();
    let mut english_names = HashSet::new();

    for export in exports {
        if !export.canonical.starts_with("elib.prelude.") {
            return Err(format!(
                "invalid canonical Prelude identity `{}`",
                export.canonical
            ));
        }
        if !canonicals.insert(export.canonical) {
            return Err(format!(
                "duplicate canonical Prelude identity `{}`",
                export.canonical
            ));
        }
        if !french_names.insert(export.french) {
            return Err(format!("duplicate French Prelude name `{}`", export.french));
        }
        if !english_names.insert(export.english) {
            return Err(format!(
                "duplicate English Prelude name `{}`",
                export.english
            ));
        }
        if keywords::lookup(LanguageMode::French, export.french).is_some() {
            return Err(format!(
                "French Prelude name `{}` collides with a reserved keyword",
                export.french
            ));
        }
        if keywords::lookup(LanguageMode::English, export.english).is_some() {
            return Err(format!(
                "English Prelude name `{}` collides with a reserved keyword",
                export.english
            ));
        }

        let function = program
            .items
            .iter()
            .find_map(|item| match item {
                ast::Item::Function(function) if function.name == export.french => Some(function),
                _ => None,
            })
            .ok_or_else(|| {
                format!(
                    "Prelude implementation `{}` for `{}` is missing",
                    export.french, export.canonical
                )
            })?;

        if function.is_entry_point {
            return Err(format!(
                "Prelude implementation `{}` must not be the entry point",
                export.french
            ));
        }
        if function.params.len() != export.params.len() {
            return Err(format!(
                "Prelude `{}` parameter count mismatch: metadata {}, source {}",
                export.canonical,
                export.params.len(),
                function.params.len()
            ));
        }
        for (index, (param, expected)) in
            function.params.iter().zip(export.params.iter()).enumerate()
        {
            if param.is_array {
                return Err(format!(
                    "Prelude `{}` parameter {index} must not be an array",
                    export.canonical
                ));
            }
            let actual = primitive_type(&param.ty.kind).ok_or_else(|| {
                format!(
                    "Prelude `{}` parameter {index} has an unsupported type",
                    export.canonical
                )
            })?;
            if actual != *expected {
                return Err(format!(
                    "Prelude `{}` parameter {index} type mismatch: metadata {:?}, source {:?}",
                    export.canonical, expected, actual
                ));
            }
        }
        let return_type = function.return_type.as_ref().ok_or_else(|| {
            format!(
                "Prelude implementation `{}` has no return type",
                export.french
            )
        })?;
        let actual_return = primitive_type(&return_type.kind).ok_or_else(|| {
            format!(
                "Prelude `{}` has an unsupported return type",
                export.canonical
            )
        })?;
        if actual_return != export.return_type {
            return Err(format!(
                "Prelude `{}` return type mismatch: metadata {:?}, source {:?}",
                export.canonical, export.return_type, actual_return
            ));
        }
    }
    Ok(())
}

fn primitive_type(kind: &ast::TypeKind) -> Option<Primitive> {
    match kind {
        ast::TypeKind::Byte => Some(Primitive::Byte),
        ast::TypeKind::Short => Some(Primitive::Short),
        ast::TypeKind::Integer => Some(Primitive::Integer),
        ast::TypeKind::Long => Some(Primitive::Long),
        ast::TypeKind::Decimal => Some(Primitive::Decimal),
        ast::TypeKind::Double => Some(Primitive::Double),
        ast::TypeKind::Boolean => Some(Primitive::Boolean),
        ast::TypeKind::Character => Some(Primitive::Character),
        ast::TypeKind::String => Some(Primitive::String),
        ast::TypeKind::Void => Some(Primitive::Void),
        ast::TypeKind::Pointer(_) | ast::TypeKind::Generic { .. } | ast::TypeKind::Named(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{validate_exports, validate_prelude, PreludeExport};
    use ec_lexer::LanguageMode;
    use ec_types::Primitive;

    fn parse(source: &str) -> ec_ast::Program {
        let lexed = ec_lexer::lex_str(source);
        assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
        let parsed = ec_parser::parse(
            source,
            lexed.tokens,
            lexed.mode,
            ec_diagnostics::Locale::English,
        );
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        parsed.program
    }

    const SOURCE: &str =
        "@lang fr;\nfonction entier addition(entier a, entier b) { returner a + b; }\n";

    fn valid_export() -> PreludeExport {
        PreludeExport {
            canonical: "elib.prelude.addition",
            french: "addition",
            english: "addition",
            params: [Primitive::Integer, Primitive::Integer],
            return_type: Primitive::Integer,
        }
    }

    #[test]
    fn bundled_prelude_metadata_matches_source() {
        validate_prelude().expect("bundled Prelude must validate");
    }

    #[test]
    fn metadata_type_mismatch_is_rejected() {
        let mut export = valid_export();
        export.params[0] = Primitive::Long;
        let error = validate_exports(&[export], &parse(SOURCE)).expect_err("mismatch");
        assert!(error.contains("type mismatch"), "{error}");
    }

    #[test]
    fn metadata_return_mismatch_is_rejected() {
        let mut export = valid_export();
        export.return_type = Primitive::Long;
        let error = validate_exports(&[export], &parse(SOURCE)).expect_err("mismatch");
        assert!(error.contains("return type mismatch"), "{error}");
    }

    #[test]
    fn missing_implementation_is_rejected() {
        let mut export = valid_export();
        export.french = "missing";
        let error = validate_exports(&[export], &parse(SOURCE)).expect_err("missing");
        assert!(error.contains("is missing"), "{error}");
    }

    #[test]
    fn duplicate_canonical_and_keyword_collisions_are_rejected() {
        let duplicate = [valid_export(), valid_export()];
        let error = validate_exports(&duplicate, &parse(SOURCE)).expect_err("duplicate");
        assert!(error.contains("duplicate canonical"), "{error}");

        let mut keyword = valid_export();
        keyword.french = "function";
        keyword.english = "function";
        let error = validate_exports(&[keyword], &parse(SOURCE)).expect_err("keyword");
        assert!(error.contains("reserved keyword"), "{error}");
    }

    #[test]
    fn parameter_count_mismatch_is_rejected() {
        let source = "@lang fr;\nfonction entier addition(entier a) { returner a; }\n";
        let error = validate_exports(&[valid_export()], &parse(source)).expect_err("count");
        assert!(error.contains("parameter count mismatch"), "{error}");
    }

    #[test]
    fn language_mode_contract_is_checked_elsewhere() {
        // The active-mode exposure is enforced by analyzer tests; this sanity check
        // documents that the metadata itself is bilingual.
        assert_eq!(LanguageMode::French.tag(), "fr");
        assert_eq!(LanguageMode::English.tag(), "en");
    }
}
