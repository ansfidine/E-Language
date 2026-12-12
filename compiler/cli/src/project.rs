//! Project-local module loading and header/implementation association.
//!
//! Quoted imports are resolved semantically as module contracts. Headers and
//! implementations remain distinct source files; no textual substitution occurs.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use ec_ast::{Item, Program};
use ec_diagnostics::{render, Diagnostic, Locale, SourceFile, Span};
use ec_lexer::{decode_source, lex_with_options, LexOptions};
use ec_parser::parse;

use crate::driver::Failure;

pub(crate) const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;
const MAX_PROJECT_FILES: usize = 256;
const MAX_PROJECT_SOURCE_BYTES: usize = 64 * 1024 * 1024;
const MAX_IMPORT_DEPTH: usize = 64;

/// One resolved module in deterministic dependency order.
#[derive(Debug, Clone)]
pub struct ModuleSpec {
    pub id: String,
    pub header_file: Option<usize>,
    pub implementation_file: Option<usize>,
    pub dependencies: Vec<String>,
    pub source_paths: Vec<String>,
    pub is_root: bool,
}

/// Parsed project sources and module graph.
pub struct LoadedProject {
    pub sources: Vec<SourceFile>,
    pub programs: Vec<Program>,
    pub modules: Vec<ModuleSpec>,
    pub root_source_index: usize,
    pub root_locale: Locale,
}

struct Loader {
    locale: Locale,
    project_root: PathBuf,
    sources: Vec<SourceFile>,
    programs: Vec<Program>,
    locales: Vec<Locale>,
    modules: Vec<ModuleSpec>,
    loaded_headers: HashMap<PathBuf, String>,
    module_paths: HashMap<String, PathBuf>,
    visiting: Vec<(String, PathBuf, usize)>,
    total_source_bytes: usize,
}

impl LoadedProject {
    /// Load a root `.e` source and recursively resolve quoted `.eh` imports.
    pub fn load(root: &str, locale: Locale) -> Result<Self, Failure> {
        let root_path = fs::canonicalize(root).map_err(|error| {
            Failure::usage(format!("cannot resolve root source `{root}`: {error}"))
        })?;
        let project_root = root_path
            .parent()
            .ok_or_else(|| Failure::usage(format!("root source `{root}` has no directory")))?
            .to_path_buf();
        let mut loader = Loader {
            locale,
            project_root,
            sources: Vec::new(),
            programs: Vec::new(),
            locales: Vec::new(),
            modules: Vec::new(),
            loaded_headers: HashMap::new(),
            module_paths: HashMap::new(),
            visiting: Vec::new(),
            total_source_bytes: 0,
        };
        let root_index = loader.parse_file(&root_path, root)?;
        let root_id = loader.module_id(&root_path);
        let root_header = root_path.with_extension("eh");
        let has_root_header = root_header.is_file();
        if has_root_header {
            let canonical = fs::canonicalize(&root_header).map_err(|error| {
                Failure::usage(format!(
                    "cannot resolve root header `{}`: {error}",
                    root_header.display()
                ))
            })?;
            loader
                .loaded_headers
                .insert(canonical.clone(), root_id.clone());
            loader.module_paths.insert(root_id.clone(), canonical);
        }

        let mut dependencies = BTreeSet::new();
        let mut header_file = None;
        if has_root_header {
            let canonical = fs::canonicalize(&root_header).unwrap_or(root_header.clone());
            if loader.root_includes_header(root_index, &canonical)? {
                let header_index =
                    loader.parse_file(&canonical, &canonical.display().to_string())?;
                header_file = Some(header_index);
                loader.scan_imports(
                    header_index,
                    &root_id,
                    true,
                    &canonical,
                    &mut dependencies,
                    1,
                )?;
            }
        }
        loader.scan_imports(
            root_index,
            &root_id,
            false,
            &root_path,
            &mut dependencies,
            1,
        )?;
        let mut source_paths = Vec::new();
        if let Some(index) = header_file {
            source_paths.push(loader.sources[index].name().to_string());
        }
        source_paths.push(loader.sources[root_index].name().to_string());
        loader.modules.push(ModuleSpec {
            id: root_id,
            header_file,
            implementation_file: Some(root_index),
            dependencies: dependencies.into_iter().collect(),
            source_paths,
            is_root: true,
        });

        let root_locale = loader.locales[root_index];
        let modules = sort_modules(loader.modules);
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
    fn root_includes_header(&self, root_index: usize, header: &Path) -> Result<bool, Failure> {
        for item in &self.programs[root_index].items {
            let Item::Include(include) = item else {
                continue;
            };
            if !include.quoted || !include.path.ends_with(".eh") {
                continue;
            }
            let candidate = self
                .project_root
                .join(&include.path)
                .canonicalize()
                .map_err(|error| {
                    self.include_failure(
                        root_index,
                        include.span,
                        "E-M0013",
                        format!("cannot resolve local header `{}`: {error}", include.path),
                    )
                })?;
            if candidate == header {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn parse_file(&mut self, path: &Path, display: &str) -> Result<usize, Failure> {
        if self.sources.len() >= MAX_PROJECT_FILES {
            return Err(Failure::usage(format!(
                "project exceeds the compiler limit of {MAX_PROJECT_FILES} source files"
            )));
        }
        let bytes = read_bounded(path)?;
        self.total_source_bytes = self
            .total_source_bytes
            .checked_add(bytes.len())
            .filter(|total| *total <= MAX_PROJECT_SOURCE_BYTES)
            .ok_or_else(|| {
                Failure::usage(format!(
                    "project exceeds the compiler limit of {MAX_PROJECT_SOURCE_BYTES} source bytes"
                ))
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
        for diagnostic in lexed.diagnostics.iter() {
            eprint!("{}", render(&source, diagnostic));
        }
        if lexed.diagnostics.has_errors() {
            return Err(Failure::source());
        }
        let parsed = parse(
            source.text(),
            lexed.tokens,
            lexed.mode,
            lexed.diagnostic_locale,
        );
        for diagnostic in parsed.diagnostics.iter() {
            eprint!("{}", render(&source, diagnostic));
        }
        if parsed.diagnostics.has_errors() {
            return Err(Failure::source());
        }
        let index = self.sources.len();
        let diagnostic_locale = lexed.diagnostic_locale;
        self.sources.push(source);
        self.programs.push(parsed.program);
        self.locales.push(diagnostic_locale);
        Ok(index)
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
        depth: usize,
    ) -> Result<(), Failure> {
        if depth > MAX_IMPORT_DEPTH {
            return Err(Failure::usage(format!(
                "import depth exceeds the compiler limit of {MAX_IMPORT_DEPTH}"
            )));
        }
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
            if !path.ends_with(".eh") {
                return Err(self.include_failure(
                    file_index,
                    span,
                    "E-M0011",
                    format!("project-local import `{path}` must name a `.eh` header"),
                ));
            }
            let target = self.resolve_local(current_path, &path, file_index, span)?;
            let target_id = self.module_id(&target);
            if target_id == module_id {
                // A header implemented by its own source may import itself.
                continue;
            }
            let dependency_id = self.load_header(&target, file_index, span, depth + 1)?;
            dependencies.insert(dependency_id);
        }
        let _ = is_header;
        Ok(())
    }

    fn load_header(
        &mut self,
        canonical: &Path,
        importer_file: usize,
        import_span: Span,
        depth: usize,
    ) -> Result<String, Failure> {
        if depth > MAX_IMPORT_DEPTH {
            return Err(Failure::usage(format!(
                "import depth exceeds the compiler limit of {MAX_IMPORT_DEPTH}"
            )));
        }
        let module_id = self.module_id(canonical);
        if self.visiting.iter().any(|(_, path, _)| path == canonical) {
            let chain = self
                .visiting
                .iter()
                .map(|(id, _, _)| id.trim_start_matches("local:").to_string())
                .collect::<Vec<_>>()
                .join(" -> ");
            return Err(self.include_failure(
                importer_file,
                import_span,
                "E-M0010",
                format!(
                    "module dependency cycle: {chain} -> {}",
                    module_id.trim_start_matches("local:")
                ),
            ));
        }
        if let Some(existing) = self.loaded_headers.get(canonical) {
            return Ok(existing.clone());
        }
        if let Some(existing_path) = self.module_paths.get(&module_id) {
            if existing_path != canonical {
                return Err(self.include_failure(
                    importer_file,
                    import_span,
                    "E-M0014",
                    format!("two different headers resolve to module identity `{module_id}`"),
                ));
            }
        }
        self.loaded_headers
            .insert(canonical.to_path_buf(), module_id.clone());
        self.module_paths
            .insert(module_id.clone(), canonical.to_path_buf());
        self.visiting
            .push((module_id.clone(), canonical.to_path_buf(), importer_file));

        let header_display = canonical.display().to_string();
        let header_index = self.parse_file(canonical, &header_display)?;
        let implementation_path = canonical.with_extension("e");
        let implementation_index = if implementation_path.is_file() {
            let implementation = fs::canonicalize(&implementation_path).map_err(|error| {
                Failure::usage(format!(
                    "cannot resolve implementation `{}`: {error}",
                    implementation_path.display()
                ))
            })?;
            Some(self.parse_file(&implementation, &implementation.display().to_string())?)
        } else {
            None
        };

        let mut dependencies = BTreeSet::new();
        self.scan_imports(
            header_index,
            &module_id,
            true,
            canonical,
            &mut dependencies,
            depth + 1,
        )?;
        if let Some(implementation_index) = implementation_index {
            let implementation_path = implementation_path.clone();
            self.scan_imports(
                implementation_index,
                &module_id,
                false,
                &implementation_path,
                &mut dependencies,
                depth + 1,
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
            dependencies: dependencies.into_iter().collect(),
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
            return Err(self.include_failure(
                file_index,
                span,
                "E-M0012",
                format!("absolute project-local import `{import}` is not allowed"),
            ));
        }
        let base = importer.parent().unwrap_or(&self.project_root);
        let candidate = base.join(import_path);
        let canonical = candidate.canonicalize().map_err(|error| {
            self.include_failure(
                file_index,
                span,
                "E-M0013",
                format!("cannot resolve local header `{import}`: {error}"),
            )
        })?;
        if !canonical.starts_with(&self.project_root) {
            return Err(self.include_failure(
                file_index,
                span,
                "E-M0012",
                format!("local import `{import}` escapes the project root"),
            ));
        }
        Ok(canonical)
    }

    fn include_failure(
        &self,
        file_index: usize,
        span: Span,
        code: &'static str,
        message: String,
    ) -> Failure {
        let source = &self.sources[file_index];
        let diagnostic = Diagnostic::error(code, message, span);
        eprint!("{}", render(source, &diagnostic));
        Failure::source()
    }
}

/// Deterministic dependency-first module order independent of import traversal.
fn sort_modules(modules: Vec<ModuleSpec>) -> Vec<ModuleSpec> {
    use std::collections::BTreeMap;
    let mut by_id: BTreeMap<String, ModuleSpec> = modules
        .into_iter()
        .map(|module| (module.id.clone(), module))
        .collect();
    let mut ordered = Vec::new();
    let mut visited = HashSet::new();
    fn visit(
        id: &str,
        by_id: &mut BTreeMap<String, ModuleSpec>,
        visited: &mut HashSet<String>,
        ordered: &mut Vec<ModuleSpec>,
    ) {
        if !visited.insert(id.to_string()) {
            return;
        }
        let dependencies = by_id
            .get(id)
            .map(|module| module.dependencies.clone())
            .unwrap_or_default();
        for dependency in dependencies {
            visit(&dependency, by_id, visited, ordered);
        }
        if let Some(module) = by_id.remove(id) {
            ordered.push(module);
        }
    }
    let ids: Vec<String> = by_id.keys().cloned().collect();
    for id in ids {
        visit(&id, &mut by_id, &mut visited, &mut ordered);
    }
    ordered
}

pub(crate) fn read_bounded(path: &Path) -> Result<Vec<u8>, Failure> {
    let file = File::open(path)
        .map_err(|error| Failure::usage(format!("cannot read `{}`: {error}", path.display())))?;
    let mut bytes = Vec::new();
    file.take(MAX_SOURCE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| Failure::usage(format!("cannot read `{}`: {error}", path.display())))?;
    if bytes.len() > MAX_SOURCE_BYTES {
        return Err(Failure::usage(format!(
            "source file `{}` exceeds the compiler limit of {MAX_SOURCE_BYTES} bytes",
            path.display()
        )));
    }
    Ok(bytes)
}

#[allow(dead_code)]
fn unused(_: HashSet<String>) {}
