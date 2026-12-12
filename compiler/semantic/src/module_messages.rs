//! Bilingual project/module diagnostics shared by the CLI module loader.
//!
//! The loader runs before semantic analysis, so it cannot use the internal
//! `SemanticMessage` enum. This module is the stable public bridge: the loader
//! supplies structured arguments and receives a stable code plus a localized
//! message. Paths, identifiers and operating-system details are interpolated
//! verbatim and are never translated.

use ec_diagnostics::Locale;

/// Why a project-local path was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathViolation {
    /// Quoted imports must be relative.
    Absolute,
    /// The canonical path leaves the project root.
    EscapesRoot,
    /// The target is not a regular file.
    NotFile,
    /// The target has the wrong source extension.
    WrongExtension,
}

/// A project-loader diagnostic before localization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleDiagnostic {
    DependencyCycle { chain: String },
    InvalidExtension { path: String },
    PathViolation { path: String, reason: PathViolation },
    MissingHeader { path: String, detail: String },
    ConflictingIdentity { module: String },
    FileLimit { limit: usize },
    SourceByteLimit { limit: usize },
    ImportDepthLimit { limit: usize, found: usize },
    TokenLimit { limit: usize },
    DeclarationLimit { limit: usize },
    EdgeLimit { limit: usize },
    DiagnosticLimit { limit: usize },
    InvalidAssociation { path: String, detail: String },
    AssociationMismatch { path: String, expected: String },
    SourceTooLarge { path: String, limit: usize },
    HeaderDependencyRequired { module: String, name: String },
}

impl ModuleDiagnostic {
    /// Stable, language-independent diagnostic code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::DependencyCycle { .. } => "E-M0010",
            Self::InvalidExtension { .. } => "E-M0011",
            Self::PathViolation { .. } => "E-M0012",
            Self::MissingHeader { .. } => "E-M0013",
            Self::ConflictingIdentity { .. } => "E-M0014",
            Self::FileLimit { .. } => "E-M0015",
            Self::SourceByteLimit { .. } => "E-M0016",
            Self::ImportDepthLimit { .. } => "E-M0017",
            Self::TokenLimit { .. } => "E-M0018",
            Self::DeclarationLimit { .. } => "E-M0019",
            Self::EdgeLimit { .. } => "E-M0020",
            Self::DiagnosticLimit { .. } => "E-M0021",
            Self::InvalidAssociation { .. } => "E-M0022",
            Self::SourceTooLarge { .. } => "E-M0023",
            Self::HeaderDependencyRequired { .. } => "E-M0024",
            Self::AssociationMismatch { .. } => "E-M0025",
        }
    }

    /// Localized message for the requested diagnostic language.
    pub fn message(&self, locale: Locale) -> String {
        match locale {
            Locale::English => self.english(),
            Locale::French => self.french(),
        }
    }

    fn english(&self) -> String {
        match self {
            Self::DependencyCycle { chain } => {
                format!("module dependency cycle: {chain}")
            }
            Self::InvalidExtension { path } => format!(
                "project-local import `{path}` must name a `.eh` header"
            ),
            Self::PathViolation { path, reason } => match reason {
                PathViolation::Absolute => {
                    format!("absolute project-local import `{path}` is not allowed")
                }
                PathViolation::EscapesRoot => {
                    format!("local import `{path}` escapes the project root")
                }
                PathViolation::NotFile => {
                    format!("project source `{path}` is not a regular file")
                }
                PathViolation::WrongExtension => {
                    format!("project source `{path}` has an invalid extension")
                }
            },
            Self::MissingHeader { path, detail } => {
                format!("cannot resolve local header `{path}`: {detail}")
            }
            Self::ConflictingIdentity { module } => {
                format!("two different headers resolve to module identity `{module}`")
            }
            Self::FileLimit { limit } => {
                format!("project exceeds the compiler limit of {limit} source files")
            }
            Self::SourceByteLimit { limit } => format!(
                "project exceeds the compiler limit of {limit} total source bytes"
            ),
            Self::ImportDepthLimit { limit, found } => format!(
                "import depth {found} exceeds the compiler limit of {limit} dependency edges"
            ),
            Self::TokenLimit { limit } => {
                format!("project exceeds the compiler limit of {limit} lexical tokens")
            }
            Self::DeclarationLimit { limit } => {
                format!("project exceeds the compiler limit of {limit} declarations")
            }
            Self::EdgeLimit { limit } => {
                format!("project exceeds the compiler limit of {limit} module import edges")
            }
            Self::DiagnosticLimit { limit } => {
                format!("project exceeds the compiler limit of {limit} diagnostics")
            }
            Self::InvalidAssociation { path, detail } => {
                format!("invalid module association for `{path}`: {detail}")
            }
            Self::SourceTooLarge { path, limit } => format!(
                "source file `{path}` exceeds the compiler limit of {limit} bytes"
            ),
            Self::AssociationMismatch { path, expected } => format!(
                "module association for `{path}` must resolve to sibling `{expected}`"
            ),
            Self::HeaderDependencyRequired { module, name } => format!(
                "public declaration `{name}` in module `{module}` uses a type that is not visible through the header's own dependencies"
            ),
        }
    }

    fn french(&self) -> String {
        match self {
            Self::DependencyCycle { chain } => {
                format!("cycle de dépendances entre modules : {chain}")
            }
            Self::InvalidExtension { path } => format!(
                "l'import local `{path}` doit désigner un en-tête `.eh`"
            ),
            Self::PathViolation { path, reason } => match reason {
                PathViolation::Absolute => format!(
                    "l'import local absolu `{path}` n'est pas autorisé"
                ),
                PathViolation::EscapesRoot => {
                    format!("l'import local `{path}` sort de la racine du projet")
                }
                PathViolation::NotFile => {
                    format!("la source du projet `{path}` n'est pas un fichier régulier")
                }
                PathViolation::WrongExtension => {
                    format!("la source du projet `{path}` a une extension invalide")
                }
            },
            Self::MissingHeader { path, detail } => {
                format!("impossible de résoudre l'en-tête local `{path}` : {detail}")
            }
            Self::ConflictingIdentity { module } => format!(
                "deux en-têtes différents correspondent à l'identité de module `{module}`"
            ),
            Self::FileLimit { limit } => format!(
                "le projet dépasse la limite du compilateur de {limit} fichiers source"
            ),
            Self::SourceByteLimit { limit } => format!(
                "le projet dépasse la limite du compilateur de {limit} octets source au total"
            ),
            Self::ImportDepthLimit { limit, found } => format!(
                "la profondeur d'import {found} dépasse la limite du compilateur de {limit} arêtes de dépendance"
            ),
            Self::TokenLimit { limit } => format!(
                "le projet dépasse la limite du compilateur de {limit} jetons lexicaux"
            ),
            Self::DeclarationLimit { limit } => format!(
                "le projet dépasse la limite du compilateur de {limit} déclarations"
            ),
            Self::EdgeLimit { limit } => format!(
                "le projet dépasse la limite du compilateur de {limit} arêtes d'import de module"
            ),
            Self::DiagnosticLimit { limit } => format!(
                "le projet dépasse la limite du compilateur de {limit} diagnostics"
            ),
            Self::InvalidAssociation { path, detail } => format!(
                "association de module invalide pour `{path}` : {detail}"
            ),
            Self::SourceTooLarge { path, limit } => format!(
                "le fichier source `{path}` dépasse la limite du compilateur de {limit} octets"
            ),
            Self::AssociationMismatch { path, expected } => format!(
                "l'association de module pour `{path}` doit correspondre au fichier frère `{expected}`"
            ),
            Self::HeaderDependencyRequired { module, name } => format!(
                "la déclaration publique `{name}` du module `{module}` utilise un type qui n'est pas visible par les dépendances propres à l'en-tête"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<ModuleDiagnostic> {
        vec![
            ModuleDiagnostic::DependencyCycle {
                chain: "a -> b -> a".to_string(),
            },
            ModuleDiagnostic::InvalidExtension {
                path: "a.e".to_string(),
            },
            ModuleDiagnostic::PathViolation {
                path: "../a.eh".to_string(),
                reason: PathViolation::EscapesRoot,
            },
            ModuleDiagnostic::MissingHeader {
                path: "a.eh".to_string(),
                detail: "not found".to_string(),
            },
            ModuleDiagnostic::ConflictingIdentity {
                module: "local:a".to_string(),
            },
            ModuleDiagnostic::FileLimit { limit: 256 },
            ModuleDiagnostic::SourceByteLimit { limit: 1 },
            ModuleDiagnostic::ImportDepthLimit {
                limit: 64,
                found: 65,
            },
            ModuleDiagnostic::TokenLimit { limit: 1 },
            ModuleDiagnostic::DeclarationLimit { limit: 1 },
            ModuleDiagnostic::EdgeLimit { limit: 1 },
            ModuleDiagnostic::DiagnosticLimit { limit: 1 },
            ModuleDiagnostic::InvalidAssociation {
                path: "a.e".to_string(),
                detail: "bad".to_string(),
            },
            ModuleDiagnostic::SourceTooLarge {
                path: "a.e".to_string(),
                limit: 1,
            },
            ModuleDiagnostic::AssociationMismatch {
                path: "a.e".to_string(),
                expected: "a.eh".to_string(),
            },
            ModuleDiagnostic::HeaderDependencyRequired {
                module: "local:a".to_string(),
                name: "Hidden".to_string(),
            },
        ]
    }

    #[test]
    fn module_diagnostics_are_bilingual_and_codes_are_stable() {
        for diagnostic in all() {
            let english = diagnostic.message(Locale::English);
            let french = diagnostic.message(Locale::French);
            assert!(!english.is_empty());
            assert!(!french.is_empty());
            assert_ne!(english, french, "{diagnostic:?}");
            assert!(diagnostic.code().starts_with("E-M"));
            assert_eq!(diagnostic.code(), diagnostic.code());
        }
    }

    #[test]
    fn paths_and_identifiers_are_not_translated() {
        let diagnostic = ModuleDiagnostic::MissingHeader {
            path: "espace café/calcul.eh".to_string(),
            detail: "No such file".to_string(),
        };
        assert!(diagnostic.message(Locale::English).contains("calcul.eh"));
        assert!(diagnostic.message(Locale::French).contains("calcul.eh"));
        assert!(diagnostic
            .message(Locale::French)
            .contains("espace café/calcul.eh"));
    }
}
