//! Project-local module loading and header/implementation association.
//!
//! Quoted imports are resolved semantically as module contracts. Headers and
//! implementations remain distinct source files; no textual substitution occurs.
//!
//! Every loaded source is canonicalized and validated against the project root.
//! Automatic sibling implementations are validated by the same path classifier
//! as explicitly imported headers. Canonicalization resolves symbolic links; it
//! is a containment check, not a complete filesystem security sandbox.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use ec_ast::{Item, Program};
use ec_diagnostics::{render, Diagnostic, Locale, SourceFile, Span};
use ec_lexer::{decode_source, lex_with_options, LexOptions};
use ec_parser::parse;
use ec_semantic::module_messages::{ModuleDiagnostic, PathViolation};

use crate::driver::Failure;

pub(crate) const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;

/// Conservative internal project limits. These are compiler safety bounds, not
/// permanent public language guarantees.
#[derive(Debug, Clone, Copy)]
struct ProjectLimits {
    files: usize,
    source_bytes: usize,
    tokens: usize,
    declarations: usize,
    edges: usize,
    diagnostics: usize,
    import_depth: usize,
    source_file_bytes: usize,
}

const DEFAULT_LIMITS: ProjectLimits = ProjectLimits {
    files: 256,
    source_bytes: 64 * 1024 * 1024,
    tokens: 4_000_000,
    declarations: 100_000,
    edges: 4_096,
    diagnostics: 1_024,
    import_depth: 64,
    source_file_bytes: MAX_SOURCE_BYTES,
};

/// One resolved module in deterministic dependency order.
#[derive(Debug, Clone)]
pub struct ModuleSpec {
    pub id: String,
    pub header_file: Option<usize>,
    pub implementation_file: Option<usize>,
    /// Public header dependencies, in deterministic order.
    pub header_dependencies: Vec<String>,
    /// Implementation-only dependencies, in deterministic order.
    pub implementation_dependencies: Vec<String>,
    pub source_paths: Vec<String>,
    pub is_root: bool,
}

impl ModuleSpec {
    /// Union of header and implementation dependencies without duplicates.
    pub fn all_dependencies(&self) -> Vec<String> {
        let mut dependencies: BTreeSet<String> = self.header_dependencies.iter().cloned().collect();
        dependencies.extend(self.implementation_dependencies.iter().cloned());
        dependencies.into_iter().collect()
    }
}

/// Parsed project sources and module graph.
pub struct LoadedProject {
    pub sources: Vec<SourceFile>,
    pub programs: Vec<Program>,
    pub modules: Vec<ModuleSpec>,
    pub root_source_index: usize,
    pub root_locale: Locale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceKind {
    RootHeader,
    Header,
    Implementation,
}

impl SourceKind {
    fn extension(self) -> &'static str {
        match self {
            Self::Implementation => ".e",
            Self::RootHeader | Self::Header => ".eh",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisitState {
    Visiting,
    Completed,
}

#[derive(Debug, Clone)]
struct VisitingEntry {
    id: String,
    path: PathBuf,
}

enum SourceReadError {
    Io(String),
    TooLarge,
}

struct Loader {
    /// Diagnostic language. Starts as the CLI fallback, then follows the root
    /// source's valid `@lang` mode.
    locale: Locale,
    limits: ProjectLimits,
    project_root: PathBuf,
    root_source: usize,
    sources: Vec<SourceFile>,
    programs: Vec<Program>,
    locales: Vec<Locale>,
    modules: Vec<ModuleSpec>,
    loaded_headers: HashMap<PathBuf, String>,
    module_paths: HashMap<String, PathBuf>,
    visiting: Vec<VisitingEntry>,
    total_source_bytes: usize,
    total_tokens: usize,
    total_declarations: usize,
    total_edges: usize,
    total_diagnostics: usize,
}

impl LoadedProject {
    /// Load a root `.e` source and recursively resolve quoted `.eh` imports.
    pub fn load(root: &str, locale: Locale) -> Result<Self, Failure> {
        Self::load_with_limits(root, locale, DEFAULT_LIMITS)
    }

    fn load_with_limits(
        root: &str,
        locale: Locale,
        limits: ProjectLimits,
    ) -> Result<Self, Failure> {
        let root_path = fs::canonicalize(root).map_err(|error| {
            Failure::usage(format!("cannot resolve root source `{root}`: {error}"))
        })?;
        let metadata = fs::metadata(&root_path).map_err(|error| {
            Failure::usage(format!("cannot inspect root source `{root}`: {error}"))
        })?;
        if !metadata.is_file() {
            return Err(Failure::usage(format!(
                "root source `{root}` is not a regular file"
            )));
        }
        if root_path.extension() != Some(OsStr::new("e")) {
            return Err(Failure::usage(format!(
                "root source `{root}` must use the `.e` extension"
            )));
        }
        let project_root = root_path
            .parent()
            .ok_or_else(|| Failure::usage(format!("root source `{root}` has no directory")))?
            .to_path_buf();
        let mut loader = Loader {
            locale,
            limits,
            project_root,
            root_source: 0,
            sources: Vec::new(),
            programs: Vec::new(),
            locales: Vec::new(),
            modules: Vec::new(),
            loaded_headers: HashMap::new(),
            module_paths: HashMap::new(),
            visiting: Vec::new(),
            total_source_bytes: 0,
            total_tokens: 0,
            total_declarations: 0,
            total_edges: 0,
            total_diagnostics: 0,
        };
        let root_index = loader.parse_file(&root_path, &root_path.display().to_string())?;
        loader.root_source = root_index;
        // Project diagnostics follow the root source mode, matching semantic
        // diagnostics. The CLI fallback only covers an absent/invalid `@lang`.
        loader.locale = loader.locales[root_index];

        let root_id = loader.module_id(&root_path);
        let root_stem = root_path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| Failure::usage("root source name must be valid UTF-8"))?
            .to_string();
        let root_header_path = root_path.with_extension("eh");
        let root_header = match fs::symlink_metadata(&root_header_path) {
            Ok(_) => Some(loader.validate_source_path(
                &root_header_path,
                SourceKind::RootHeader,
                Some(&format!("{root_stem}.eh")),
                root_index,
                None,
            )?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(loader.failure(
                    ModuleDiagnostic::InvalidAssociation {
                        path: root_header_path.display().to_string(),
                        detail: error.to_string(),
                    },
                    Some(root_index),
                    None,
                ))
            }
        };

        if let Some(header) = &root_header {
            loader.module_paths.insert(root_id.clone(), header.clone());
        }
        loader.visiting.push(VisitingEntry {
            id: root_id.clone(),
            path: root_header.clone().unwrap_or_else(|| root_path.clone()),
        });

        let header_file = match &root_header {
            Some(header) => Some(loader.parse_file(header, &header.display().to_string())?),
            None => None,
        };
        let mut header_dependencies = BTreeSet::new();
        let mut implementation_dependencies = BTreeSet::new();
        if let (Some(header_index), Some(header_path)) = (header_file, root_header.as_ref()) {
            loader.scan_imports(
                header_index,
                &root_id,
                true,
                header_path,
                &mut header_dependencies,
                0,
            )?;
        }
        loader.scan_imports(
            root_index,
            &root_id,
            false,
            &root_path,
            &mut implementation_dependencies,
            0,
        )?;
        loader.visiting.pop();

        let mut source_paths = Vec::new();
        if let Some(index) = header_file {
            source_paths.push(loader.sources[index].name().to_string());
        }
        source_paths.push(loader.sources[root_index].name().to_string());
        loader.modules.push(ModuleSpec {
            id: root_id,
            header_file,
            implementation_file: Some(root_index),
            header_dependencies: header_dependencies.into_iter().collect(),
            implementation_dependencies: implementation_dependencies.into_iter().collect(),
            source_paths,
            is_root: true,
        });

        let root_locale = loader.locales[root_index];
        let mut modules = match sort_modules(std::mem::take(&mut loader.modules)) {
            Ok(modules) => modules,
            Err(chain) => {
                return Err(loader.failure(
                    ModuleDiagnostic::DependencyCycle { chain },
                    Some(root_index),
                    None,
                ))
            }
        };
        loader.validate_import_depths(&modules, root_index)?;
        modules.shrink_to_fit();
        Ok(LoadedProject {
            sources: loader.sources,
            programs: loader.programs,
            modules,
            root_source_index: root_index,
            root_locale,
        })
    }
}

impl Loader {
    fn parse_file(&mut self, path: &Path, display: &str) -> Result<usize, Failure> {
        if self.sources.len() >= self.limits.files {
            return Err(self.failure(
                ModuleDiagnostic::FileLimit {
                    limit: self.limits.files,
                },
                None,
                None,
            ));
        }
        let bytes = match read_source_bytes(path, self.limits.source_file_bytes) {
            Ok(bytes) => bytes,
            Err(SourceReadError::TooLarge) => {
                return Err(self.failure(
                    ModuleDiagnostic::SourceTooLarge {
                        path: display.to_string(),
                        limit: self.limits.source_file_bytes,
                    },
                    None,
                    None,
                ))
            }
            Err(SourceReadError::Io(detail)) => {
                return Err(self.failure(
                    ModuleDiagnostic::InvalidAssociation {
                        path: display.to_string(),
                        detail,
                    },
                    None,
                    None,
                ))
            }
        };
        self.total_source_bytes = self
            .total_source_bytes
            .checked_add(bytes.len())
            .filter(|total| *total <= self.limits.source_bytes)
            .ok_or_else(|| {
                self.failure(
                    ModuleDiagnostic::SourceByteLimit {
                        limit: self.limits.source_bytes,
                    },
                    None,
                    None,
                )
            })?;
        let text = match decode_source(bytes, self.locale) {
            Ok(text) => text,
            Err(diagnostic) => {
                let source = SourceFile::new(display, String::new());
                eprint!("{}", render(&source, &diagnostic));
                return Err(Failure::source());
            }
        };
        let source = SourceFile::new(display, text);
        let lexed = lex_with_options(
            &source,
            LexOptions {
                diagnostic_locale: self.locale,
            },
        );
        self.account_diagnostics(lexed.diagnostics.len())?;
        for diagnostic in lexed.diagnostics.iter() {
            eprint!("{}", render(&source, diagnostic));
        }
        if lexed.diagnostics.has_errors() {
            return Err(Failure::source());
        }
        self.total_tokens = self
            .total_tokens
            .checked_add(lexed.tokens.len())
            .filter(|total| *total <= self.limits.tokens)
            .ok_or_else(|| {
                self.failure(
                    ModuleDiagnostic::TokenLimit {
                        limit: self.limits.tokens,
                    },
                    None,
                    None,
                )
            })?;
        let parsed = parse(
            source.text(),
            lexed.tokens,
            lexed.mode,
            lexed.diagnostic_locale,
        );
        self.account_diagnostics(parsed.diagnostics.len())?;
        for diagnostic in parsed.diagnostics.iter() {
            eprint!("{}", render(&source, diagnostic));
        }
        if parsed.diagnostics.has_errors() {
            return Err(Failure::source());
        }
        let declarations = count_declarations(&parsed.program);
        self.total_declarations = self
            .total_declarations
            .checked_add(declarations)
            .filter(|total| *total <= self.limits.declarations)
            .ok_or_else(|| {
                self.failure(
                    ModuleDiagnostic::DeclarationLimit {
                        limit: self.limits.declarations,
                    },
                    None,
                    None,
                )
            })?;
        let index = self.sources.len();
        let diagnostic_locale = lexed.diagnostic_locale;
        self.sources.push(source);
        self.programs.push(parsed.program);
        self.locales.push(diagnostic_locale);
        Ok(index)
    }

    fn account_diagnostics(&mut self, count: usize) -> Result<(), Failure> {
        self.total_diagnostics = self
            .total_diagnostics
            .checked_add(count)
            .filter(|total| *total <= self.limits.diagnostics)
            .ok_or_else(|| {
                self.failure(
                    ModuleDiagnostic::DiagnosticLimit {
                        limit: self.limits.diagnostics,
                    },
                    None,
                    None,
                )
            })?;
        Ok(())
    }

    fn module_id(&self, path: &Path) -> String {
        let relative = path.strip_prefix(&self.project_root).unwrap_or(path);
        let mut components = Vec::new();
        for component in relative.components() {
            match component {
                Component::Normal(value) => components.push(value.to_string_lossy().to_string()),
                Component::ParentDir => components.push("..".to_string()),
                Component::CurDir => {}
                Component::RootDir | Component::Prefix(_) => {}
            }
        }
        let mut relative = components.join("/");
        if let Some(stem) = relative
            .strip_suffix(".eh")
            .or_else(|| relative.strip_suffix(".e"))
        {
            relative = stem.to_string();
        }
        format!("local:{relative}")
    }

    #[allow(clippy::too_many_arguments)]
    fn scan_imports(
        &mut self,
        file_index: usize,
        module_id: &str,
        is_header: bool,
        current_path: &Path,
        dependencies: &mut BTreeSet<String>,
        module_depth: usize,
    ) -> Result<(), Failure> {
        let imports: Vec<(String, Span)> = self.programs[file_index]
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Include(include) if include.quoted => {
                    Some((include.path.clone(), include.span))
                }
                _ => None,
            })
            .collect();
        for (path, span) in imports {
            self.total_edges = self
                .total_edges
                .checked_add(1)
                .filter(|total| *total <= self.limits.edges)
                .ok_or_else(|| {
                    self.failure(
                        ModuleDiagnostic::EdgeLimit {
                            limit: self.limits.edges,
                        },
                        Some(file_index),
                        Some(span),
                    )
                })?;
            if !path.ends_with(".eh") {
                return Err(self.failure(
                    ModuleDiagnostic::InvalidExtension { path },
                    Some(file_index),
                    Some(span),
                ));
            }
            let target = self.resolve_local(current_path, &path, file_index, span)?;
            let target_id = self.module_id(&target);
            if target_id == module_id {
                // An implementation may import its own associated header. A
                // header importing itself is always a cycle.
                if !is_header
                    && self
                        .module_paths
                        .get(module_id)
                        .map(|header| header == &target)
                        .unwrap_or(false)
                {
                    continue;
                }
                return Err(self.cycle_failure(file_index, span, module_id));
            }
            let target_depth = module_depth.checked_add(1).ok_or_else(|| {
                self.failure(
                    ModuleDiagnostic::ImportDepthLimit {
                        limit: self.limits.import_depth,
                        found: usize::MAX,
                    },
                    Some(file_index),
                    Some(span),
                )
            })?;
            if target_depth > self.limits.import_depth {
                return Err(self.failure(
                    ModuleDiagnostic::ImportDepthLimit {
                        limit: self.limits.import_depth,
                        found: target_depth,
                    },
                    Some(file_index),
                    Some(span),
                ));
            }
            let dependency_id = self.load_header(&target, file_index, span, target_depth)?;
            dependencies.insert(dependency_id);
        }
        Ok(())
    }

    fn load_header(
        &mut self,
        canonical: &Path,
        importer_file: usize,
        import_span: Span,
        module_depth: usize,
    ) -> Result<String, Failure> {
        if self.visiting.iter().any(|entry| entry.path == canonical) {
            let target_id = self.module_id(canonical);
            return Err(self.cycle_failure(importer_file, import_span, &target_id));
        }
        if let Some(existing) = self.loaded_headers.get(canonical) {
            return Ok(existing.clone());
        }
        let module_id = self.module_id(canonical);
        if let Some(existing_path) = self.module_paths.get(&module_id) {
            if existing_path != canonical {
                return Err(self.failure(
                    ModuleDiagnostic::ConflictingIdentity { module: module_id },
                    Some(importer_file),
                    Some(import_span),
                ));
            }
        }
        self.loaded_headers
            .insert(canonical.to_path_buf(), module_id.clone());
        self.module_paths
            .insert(module_id.clone(), canonical.to_path_buf());
        self.visiting.push(VisitingEntry {
            id: module_id.clone(),
            path: canonical.to_path_buf(),
        });

        let header_display = canonical.display().to_string();
        let header_index = self.parse_file(canonical, &header_display)?;
        let implementation_path = canonical.with_extension("e");
        let implementation_index = match fs::symlink_metadata(&implementation_path) {
            Ok(_) => {
                let expected = implementation_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(str::to_string);
                let implementation = self.validate_source_path(
                    &implementation_path,
                    SourceKind::Implementation,
                    expected.as_deref(),
                    importer_file,
                    Some(import_span),
                )?;
                Some(self.parse_file(&implementation, &implementation.display().to_string())?)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(self.failure(
                    ModuleDiagnostic::InvalidAssociation {
                        path: implementation_path.display().to_string(),
                        detail: error.to_string(),
                    },
                    Some(importer_file),
                    Some(import_span),
                ))
            }
        };

        let mut header_dependencies = BTreeSet::new();
        let mut implementation_dependencies = BTreeSet::new();
        self.scan_imports(
            header_index,
            &module_id,
            true,
            canonical,
            &mut header_dependencies,
            module_depth,
        )?;
        if let Some(implementation_index) = implementation_index {
            self.scan_imports(
                implementation_index,
                &module_id,
                false,
                &implementation_path,
                &mut implementation_dependencies,
                module_depth,
            )?;
        }

        self.visiting.pop();
        let mut source_paths = vec![header_display];
        if let Some(index) = implementation_index {
            source_paths.push(self.sources[index].name().to_string());
        }
        self.modules.push(ModuleSpec {
            id: module_id.clone(),
            header_file: Some(header_index),
            implementation_file: implementation_index,
            header_dependencies: header_dependencies.into_iter().collect(),
            implementation_dependencies: implementation_dependencies.into_iter().collect(),
            source_paths,
            is_root: false,
        });
        Ok(module_id)
    }

    fn resolve_local(
        &self,
        importer: &Path,
        import: &str,
        file_index: usize,
        span: Span,
    ) -> Result<PathBuf, Failure> {
        let import_path = Path::new(import);
        if import_path.is_absolute() {
            return Err(self.failure(
                ModuleDiagnostic::PathViolation {
                    path: import.to_string(),
                    reason: PathViolation::Absolute,
                },
                Some(file_index),
                Some(span),
            ));
        }
        let base = importer.parent().unwrap_or(&self.project_root);
        let candidate = base.join(import_path);
        self.validate_source_path(&candidate, SourceKind::Header, None, file_index, Some(span))
    }

    fn validate_source_path(
        &self,
        candidate: &Path,
        kind: SourceKind,
        expected_file_name: Option<&str>,
        source_index: usize,
        span: Option<Span>,
    ) -> Result<PathBuf, Failure> {
        let canonical = fs::canonicalize(candidate).map_err(|error| {
            let diagnostic = if matches!(kind, SourceKind::RootHeader | SourceKind::Implementation)
            {
                ModuleDiagnostic::InvalidAssociation {
                    path: candidate.display().to_string(),
                    detail: error.to_string(),
                }
            } else {
                ModuleDiagnostic::MissingHeader {
                    path: candidate.display().to_string(),
                    detail: error.to_string(),
                }
            };
            self.failure(diagnostic, Some(source_index), span)
        })?;
        if !canonical.starts_with(&self.project_root) {
            return Err(self.failure(
                ModuleDiagnostic::PathViolation {
                    path: candidate.display().to_string(),
                    reason: PathViolation::EscapesRoot,
                },
                Some(source_index),
                span,
            ));
        }
        let metadata = fs::metadata(&canonical).map_err(|error| {
            self.failure(
                ModuleDiagnostic::InvalidAssociation {
                    path: canonical.display().to_string(),
                    detail: error.to_string(),
                },
                Some(source_index),
                span,
            )
        })?;
        if !metadata.is_file() {
            return Err(self.failure(
                ModuleDiagnostic::PathViolation {
                    path: canonical.display().to_string(),
                    reason: PathViolation::NotFile,
                },
                Some(source_index),
                span,
            ));
        }
        let extension = kind.extension();
        if canonical.extension() != Some(OsStr::new(&extension[1..])) {
            let diagnostic = if kind == SourceKind::Header {
                ModuleDiagnostic::InvalidExtension {
                    path: candidate.display().to_string(),
                }
            } else {
                ModuleDiagnostic::PathViolation {
                    path: canonical.display().to_string(),
                    reason: PathViolation::WrongExtension,
                }
            };
            return Err(self.failure(diagnostic, Some(source_index), span));
        }
        if let Some(expected) = expected_file_name {
            if canonical.file_name() != Some(OsStr::new(expected)) {
                return Err(self.failure(
                    ModuleDiagnostic::AssociationMismatch {
                        path: canonical.display().to_string(),
                        expected: expected.to_string(),
                    },
                    Some(source_index),
                    span,
                ));
            }
        }
        Ok(canonical)
    }

    fn cycle_failure(&self, file_index: usize, span: Span, target_id: &str) -> Failure {
        let start = self
            .visiting
            .iter()
            .position(|entry| entry.id == target_id)
            .unwrap_or(0);
        let mut chain: Vec<String> = self.visiting[start..]
            .iter()
            .map(|entry| entry.id.trim_start_matches("local:").to_string())
            .collect();
        chain.push(target_id.trim_start_matches("local:").to_string());
        self.failure(
            ModuleDiagnostic::DependencyCycle {
                chain: chain.join(" -> "),
            },
            Some(file_index),
            Some(span),
        )
    }

    fn validate_import_depths(
        &self,
        modules: &[ModuleSpec],
        root_index: usize,
    ) -> Result<(), Failure> {
        let mut depths: BTreeMap<String, usize> = BTreeMap::new();
        let root = modules
            .iter()
            .find(|module| module.is_root)
            .map(|module| module.id.clone());
        let Some(root) = root else {
            return Ok(());
        };
        depths.insert(root, 0);
        // `sort_modules` is dependency-first, so reversing it processes every
        // dependent before its dependencies exactly once.
        for module in modules.iter().rev() {
            let Some(depth) = depths.get(&module.id).copied() else {
                continue;
            };
            for dependency in module.all_dependencies() {
                let next = depth.saturating_add(1);
                if next > self.limits.import_depth {
                    return Err(self.failure(
                        ModuleDiagnostic::ImportDepthLimit {
                            limit: self.limits.import_depth,
                            found: next,
                        },
                        Some(root_index),
                        None,
                    ));
                }
                depths
                    .entry(dependency)
                    .and_modify(|existing| *existing = (*existing).max(next))
                    .or_insert(next);
            }
        }
        Ok(())
    }

    fn failure(
        &self,
        diagnostic: ModuleDiagnostic,
        source_index: Option<usize>,
        span: Option<Span>,
    ) -> Failure {
        let code = diagnostic.code();
        let message = diagnostic.message(self.locale);
        if let Some(index) = source_index {
            let error = Diagnostic::error(code, message, span);
            eprint!("{}", render(&self.sources[index], &error));
        } else {
            eprintln!("error[{code}]: {message}");
        }
        Failure {
            exit: 1,
            message: String::new(),
            code: Some(code),
        }
    }
}

/// Deterministic dependency-first module order independent of import traversal.
///
/// This is a second, independent cycle check: even if traversal missed an edge,
/// topological sorting rejects a cyclic graph rather than silently accepting a
/// previously visited node.
fn sort_modules(modules: Vec<ModuleSpec>) -> Result<Vec<ModuleSpec>, String> {
    let mut by_id: BTreeMap<String, ModuleSpec> = modules
        .into_iter()
        .map(|module| (module.id.clone(), module))
        .collect();
    let mut ordered = Vec::new();
    let mut states: HashMap<String, VisitState> = HashMap::new();
    let mut stack: Vec<String> = Vec::new();

    fn visit(
        id: &str,
        by_id: &mut BTreeMap<String, ModuleSpec>,
        states: &mut HashMap<String, VisitState>,
        stack: &mut Vec<String>,
        ordered: &mut Vec<ModuleSpec>,
    ) -> Result<(), String> {
        match states.get(id) {
            Some(VisitState::Completed) => return Ok(()),
            Some(VisitState::Visiting) => {
                let start = stack.iter().position(|entry| entry == id).unwrap_or(0);
                let mut chain: Vec<String> = stack[start..]
                    .iter()
                    .map(|entry| entry.trim_start_matches("local:").to_string())
                    .collect();
                chain.push(id.trim_start_matches("local:").to_string());
                return Err(chain.join(" -> "));
            }
            None => {}
        }
        states.insert(id.to_string(), VisitState::Visiting);
        stack.push(id.to_string());
        let dependencies = by_id
            .get(id)
            .map(ModuleSpec::all_dependencies)
            .unwrap_or_default();
        for dependency in dependencies {
            if by_id.contains_key(&dependency) {
                visit(&dependency, by_id, states, stack, ordered)?;
            }
        }
        stack.pop();
        states.insert(id.to_string(), VisitState::Completed);
        if let Some(module) = by_id.remove(id) {
            ordered.push(module);
        }
        Ok(())
    }

    let ids: Vec<String> = by_id.keys().cloned().collect();
    for id in ids {
        visit(&id, &mut by_id, &mut states, &mut stack, &mut ordered)?;
    }
    Ok(ordered)
}

fn count_declarations(program: &Program) -> usize {
    let mut count = 0usize;
    for item in &program.items {
        count = count.saturating_add(1);
        match item {
            Item::Function(function) => {
                count = count.saturating_add(function.params.len());
            }
            Item::Prototype(prototype) => {
                count = count.saturating_add(prototype.params.len());
            }
            Item::Struct(structure) => {
                count = count.saturating_add(structure.fields.len());
            }
            Item::ExternalBlock(block) => {
                for function in &block.functions {
                    count = count.saturating_add(1 + function.params.len());
                }
            }
            Item::Include(_) => {}
        }
    }
    count
}

fn read_source_bytes(path: &Path, limit: usize) -> Result<Vec<u8>, SourceReadError> {
    let file = File::open(path).map_err(|error| SourceReadError::Io(error.to_string()))?;
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| SourceReadError::Io(error.to_string()))?;
    if bytes.len() > limit {
        return Err(SourceReadError::TooLarge);
    }
    Ok(bytes)
}

#[cfg(test)]
pub(crate) fn read_bounded(path: &Path) -> Result<Vec<u8>, Failure> {
    match read_source_bytes(path, MAX_SOURCE_BYTES) {
        Ok(bytes) => Ok(bytes),
        Err(SourceReadError::TooLarge) => Err(Failure::usage(format!(
            "source file `{}` exceeds the compiler limit of {MAX_SOURCE_BYTES} bytes",
            path.display()
        ))),
        Err(SourceReadError::Io(detail)) => Err(Failure::usage(format!(
            "cannot read `{}`: {detail}",
            path.display()
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(id: &str, dependencies: &[&str]) -> ModuleSpec {
        ModuleSpec {
            id: format!("local:{id}"),
            header_file: None,
            implementation_file: None,
            header_dependencies: Vec::new(),
            implementation_dependencies: dependencies
                .iter()
                .map(|dependency| format!("local:{dependency}"))
                .collect(),
            source_paths: vec![format!("{id}.e")],
            is_root: id == "main",
        }
    }

    #[test]
    fn topological_sort_accepts_diamonds_and_orders_dependencies_first() {
        let modules = vec![
            module("main", &["a", "b"]),
            module("a", &["c"]),
            module("b", &["c"]),
            module("c", &[]),
        ];
        let ordered = sort_modules(modules).expect("diamond graph");
        let ids: Vec<&str> = ordered.iter().map(|module| module.id.as_str()).collect();
        assert_eq!(ids, vec!["local:c", "local:a", "local:b", "local:main"]);
    }

    #[test]
    fn topological_sort_rejects_three_module_cycles() {
        let error = sort_modules(vec![
            module("main", &["a"]),
            module("a", &["b"]),
            module("b", &["c"]),
            module("c", &["a"]),
        ])
        .expect_err("cycle");
        assert!(error.contains("a -> b -> c -> a"), "{error}");
    }

    #[test]
    fn declaration_counter_is_checked_bounded() {
        let lexed = ec_lexer::lex_str(
            "@lang en;\nstruct S { integer a; integer b; }\nfunction integer f(integer x, integer y);\n",
        );
        assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
        let parsed = parse(
            "@lang en;\nstruct S { integer a; integer b; }\nfunction integer f(integer x, integer y);\n",
            lexed.tokens,
            lexed.mode,
            lexed.diagnostic_locale,
        );
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        assert_eq!(count_declarations(&parsed.program), 6);
    }
}

#[cfg(test)]
mod audit_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct TestProject {
        root: PathBuf,
    }

    impl TestProject {
        fn new(label: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "ec-do017-{label}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).expect("create test project");
            Self { root }
        }

        fn write(&self, relative: &str, contents: &str) -> PathBuf {
            let path = self.root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("create parent");
            }
            fs::write(&path, contents).expect("write test source");
            path
        }

        fn main(&self) -> String {
            self.root.join("main.e").display().to_string()
        }
    }

    impl Drop for TestProject {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn load_code(project: &TestProject, limits: ProjectLimits) -> Option<&'static str> {
        match LoadedProject::load_with_limits(&project.main(), Locale::English, limits) {
            Ok(_) => None,
            Err(failure) => failure.code,
        }
    }

    fn limits() -> ProjectLimits {
        DEFAULT_LIMITS
    }

    #[test]
    fn header_and_implementation_dependencies_are_separate() {
        let project = TestProject::new("dependency-separation");
        project.write(
            "main.e",
            "@lang en;\n#include \"a.eh\"\n\nfunction main() { return 0; }\n",
        );
        project.write("a.eh", "@lang en;\n#include \"b.eh\"\n");
        project.write("a.e", "@lang en;\n#include \"a.eh\"\n#include \"c.eh\"\n");
        project.write("b.eh", "@lang en;\n");
        project.write("c.eh", "@lang en;\n");
        let loaded = LoadedProject::load(&project.main(), Locale::English).expect("load");
        let module = loaded
            .modules
            .iter()
            .find(|module| module.id == "local:a")
            .expect("module a");
        assert_eq!(module.header_dependencies, vec!["local:b".to_string()]);
        assert_eq!(
            module.implementation_dependencies,
            vec!["local:c".to_string()]
        );
        assert_eq!(
            module.all_dependencies(),
            vec!["local:b".to_string(), "local:c".to_string()]
        );
    }

    #[test]
    fn depth_is_measured_once_per_dependency_edge() {
        let project = TestProject::new("depth");
        project.write(
            "main.e",
            "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n",
        );
        project.write("a.eh", "@lang en;\n#include \"b.eh\"\n");
        project.write("b.eh", "@lang en;\n");
        let exact = ProjectLimits {
            import_depth: 2,
            ..limits()
        };
        assert_eq!(load_code(&project, exact), None);

        project.write("b.eh", "@lang en;\n#include \"c.eh\"\n");
        project.write("c.eh", "@lang en;\n");
        let rejected = load_code(&project, exact);
        assert_eq!(rejected, Some("E-M0017"));
    }

    #[test]
    fn cached_dependencies_cannot_hide_an_excessively_deep_path() {
        let project = TestProject::new("cached-depth");
        project.write(
            "main.e",
            "@lang en;\n#include \"a.eh\"\n#include \"b.eh\"\nfunction main() { return 0; }\n",
        );
        project.write("a.eh", "@lang en;\n#include \"c.eh\"\n");
        project.write("b.eh", "@lang en;\n#include \"d.eh\"\n");
        project.write("c.eh", "@lang en;\n#include \"f.eh\"\n");
        project.write("d.eh", "@lang en;\n#include \"e.eh\"\n");
        project.write("e.eh", "@lang en;\n#include \"c.eh\"\n");
        project.write("f.eh", "@lang en;\n#include \"g.eh\"\n");
        project.write("g.eh", "@lang en;\n");
        // The shallow A path reaches G at depth 4. The B -> D -> E -> C path
        // is still valid at depth 4, but C -> F -> G would reach depth 6 when
        // the previously cached subgraph is accounted for.
        let rejected = ProjectLimits {
            import_depth: 5,
            ..limits()
        };
        assert_eq!(load_code(&project, rejected), Some("E-M0017"));
    }

    #[test]
    fn project_resource_limits_are_enforced_with_checked_codes() {
        let project = TestProject::new("limits");
        project.write("main.e", "@lang en;\nfunction main() { return 0; }\n");
        project.write("a.eh", "@lang en;\n");

        let too_few_files = ProjectLimits {
            files: 1,
            ..limits()
        };
        project.write(
            "main.e",
            "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n",
        );
        assert_eq!(load_code(&project, too_few_files), Some("E-M0015"));

        let too_few_bytes = ProjectLimits {
            source_bytes: 5,
            ..limits()
        };
        assert_eq!(load_code(&project, too_few_bytes), Some("E-M0016"));

        let too_few_tokens = ProjectLimits {
            tokens: 1,
            ..limits()
        };
        assert_eq!(load_code(&project, too_few_tokens), Some("E-M0018"));

        let no_declarations = ProjectLimits {
            declarations: 0,
            ..limits()
        };
        assert_eq!(load_code(&project, no_declarations), Some("E-M0019"));

        let no_edges = ProjectLimits {
            edges: 0,
            ..limits()
        };
        assert_eq!(load_code(&project, no_edges), Some("E-M0020"));

        let tiny_file = ProjectLimits {
            source_file_bytes: 5,
            ..limits()
        };
        assert_eq!(load_code(&project, tiny_file), Some("E-M0023"));

        project.write("main.e", "@lang en;\n?\n");
        let no_diagnostics = ProjectLimits {
            diagnostics: 0,
            ..limits()
        };
        assert_eq!(load_code(&project, no_diagnostics), Some("E-M0021"));
    }

    #[test]
    fn automatic_root_header_is_validated_even_without_an_import() {
        let project = TestProject::new("root-header");
        project.write("main.e", "@lang en;\nfunction main() { return 0; }\n");
        project.write("main.eh", "@lang en;\nfunction integer declared();\n");
        let loaded = LoadedProject::load(&project.main(), Locale::English).expect("load");
        let root = loaded
            .modules
            .iter()
            .find(|module| module.is_root)
            .expect("root module");
        assert!(root.header_file.is_some());
    }
}
