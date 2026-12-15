//! Symbol tables and lexical scopes (M04.1).
//!
//! Identifiers get stable [`SymbolId`]s. Scopes form a tree from the program
//! scope through function and block scopes. Duplicate declarations are
//! detected **per scope**; shadowing of an outer scope is currently allowed and
//! remains an explicit policy decision (see `PROJECT_STATUS.md`).

use ec_diagnostics::Span;
use ec_types::TypeId;

/// Stable identifier for a declared symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SymbolId(u32);

impl SymbolId {
    /// Numeric index, stable within one analysis.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Stable identifier for a lexical scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ScopeId(u32);

impl ScopeId {
    /// Numeric index, stable within one analysis.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Kind of lexical scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    /// Automatically imported Prelude declarations (ADR-018/019/020).
    Prelude,
    Program,
    /// One source/header module in a multi-file project.
    Module,
    Function,
    Block,
}

/// Category of a declared symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    Variable,
    Parameter,
    Function,
    ExternalFunction,
    EntryPoint,
    /// Implicit or explicit read-only simplified-loop counter.
    LoopCounter,
    /// Imported ELib allocation function.
    MemoryAllocate,
    /// Imported ELib release function.
    MemoryFree,
    /// Imported ELib reallocation function.
    MemoryReallocate,
    /// Imported ELib allocation-size query.
    MemorySize,
    /// Imported ELib typed copy.
    MemoryCopy,
    /// Imported ELib overlapping typed move.
    MemoryMove,
    /// Imported ELib typed fill.
    MemoryFill,
    /// Approved file mode or status constant.
    FileConstant(crate::file::FileConstant),
    /// Approved mathematical value constant.
    MathConstant(crate::math::MathConstant),
    /// Approved mathematical status constant.
    MathStatusConstant(crate::math::MathStatus),
}

/// A declared symbol with its declaration provenance.
#[derive(Debug, Clone)]
pub struct Symbol {
    pub id: SymbolId,
    pub name: String,
    pub kind: SymbolKind,
    pub declaration_span: Span,
    pub scope: ScopeId,
    pub type_id: Option<TypeId>,
    /// Canonical implementation symbol for a bilingual export alias (ADR-019).
    pub canonical: Option<SymbolId>,
}

/// A lexical scope.
#[derive(Debug, Clone)]
pub struct Scope {
    id: ScopeId,
    parent: Option<ScopeId>,
    kind: ScopeKind,
    symbols: Vec<SymbolId>,
}

impl Scope {
    /// Scope identifier.
    pub fn id(&self) -> ScopeId {
        self.id
    }

    /// Parent scope, if any.
    pub fn parent(&self) -> Option<ScopeId> {
        self.parent
    }

    /// Scope category.
    pub fn kind(&self) -> ScopeKind {
        self.kind
    }

    /// Symbols declared directly in this scope, in declaration order.
    pub fn symbols(&self) -> &[SymbolId] {
        &self.symbols
    }
}

/// Deterministic symbol table with a program scope at index 0.
#[derive(Debug, Clone)]
pub struct SymbolTable {
    symbols: Vec<Symbol>,
    scopes: Vec<Scope>,
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}

impl SymbolTable {
    /// Create a table containing the empty program scope.
    pub fn new() -> Self {
        Self {
            symbols: Vec::new(),
            scopes: vec![Scope {
                id: ScopeId(0),
                parent: None,
                kind: ScopeKind::Program,
                symbols: Vec::new(),
            }],
        }
    }

    /// Create a table with a Prelude scope as the root and a program scope as
    /// its child. Returns `(table, prelude_scope, program_scope)`.
    pub fn new_with_prelude() -> (Self, ScopeId, ScopeId) {
        let mut table = Self {
            symbols: Vec::new(),
            scopes: vec![Scope {
                id: ScopeId(0),
                parent: None,
                kind: ScopeKind::Prelude,
                symbols: Vec::new(),
            }],
        };
        let prelude = ScopeId(0);
        let program = table.new_scope(prelude, ScopeKind::Program);
        (table, prelude, program)
    }

    /// The root program scope.
    pub fn program_scope(&self) -> ScopeId {
        ScopeId(0)
    }

    /// Create a child scope and return its stable ID.
    pub fn new_scope(&mut self, parent: ScopeId, kind: ScopeKind) -> ScopeId {
        let id = ScopeId(self.scopes.len() as u32);
        self.scopes.push(Scope {
            id,
            parent: Some(parent),
            kind,
            symbols: Vec::new(),
        });
        id
    }

    /// Declare a symbol in `scope`.
    ///
    /// Returns the existing symbol ID if a declaration with the same name
    /// already exists **in that scope** (duplicate declaration).
    pub fn declare(
        &mut self,
        scope: ScopeId,
        name: impl Into<String>,
        kind: SymbolKind,
        declaration_span: Span,
        type_id: Option<TypeId>,
    ) -> Result<SymbolId, SymbolId> {
        let name = name.into();
        if let Some(existing) = self.find_in_scope(scope, &name) {
            return Err(existing);
        }
        let id = SymbolId(self.symbols.len() as u32);
        self.symbols.push(Symbol {
            id,
            name,
            kind,
            declaration_span,
            scope,
            type_id,
            canonical: None,
        });
        if let Some(scope_data) = self.scopes.get_mut(scope.index()) {
            scope_data.symbols.push(id);
        }
        Ok(id)
    }

    /// Resolve a name from `scope` outward through parent scopes.
    pub fn lookup(&self, scope: ScopeId, name: &str) -> Option<SymbolId> {
        let mut current = scope;
        loop {
            if let Some(id) = self.find_in_scope(current, name) {
                return Some(id);
            }
            let parent = self.scopes.get(current.index())?.parent?;
            current = parent;
        }
    }

    /// Access a symbol by ID.
    pub fn symbol(&self, id: SymbolId) -> Option<&Symbol> {
        self.symbols.get(id.index())
    }

    /// Access a scope by ID.
    pub fn scope(&self, id: ScopeId) -> Option<&Scope> {
        self.scopes.get(id.index())
    }

    /// Mark an alias symbol as resolving to a canonical implementation symbol.
    pub fn set_canonical(&mut self, alias: SymbolId, canonical: SymbolId) {
        if let Some(symbol) = self.symbols.get_mut(alias.index()) {
            symbol.canonical = Some(canonical);
        }
    }

    /// Canonical implementation symbol for an alias (or the symbol itself).
    pub fn canonical_symbol(&self, id: SymbolId) -> SymbolId {
        self.symbols
            .get(id.index())
            .and_then(|symbol| symbol.canonical)
            .unwrap_or(id)
    }

    /// Resolve a name in enclosing scopes, excluding the current scope.
    pub fn lookup_outer(&self, scope: ScopeId, name: &str) -> Option<SymbolId> {
        let parent = self.scopes.get(scope.index())?.parent?;
        self.lookup(parent, name)
    }

    /// Number of declared symbols.
    pub fn len(&self) -> usize {
        self.symbols.len()
    }

    /// All declared symbols in declaration order.
    pub fn symbols(&self) -> &[Symbol] {
        &self.symbols
    }

    /// Whether no symbols exist.
    pub fn is_empty(&self) -> bool {
        self.symbols.is_empty()
    }

    /// Look up a name only in the given scope (ignoring parents).
    pub fn find_in_scope(&self, scope: ScopeId, name: &str) -> Option<SymbolId> {
        self.scopes
            .get(scope.index())?
            .symbols
            .iter()
            .rev()
            .find(|id| self.symbols[id.index()].name == name)
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use ec_diagnostics::Span;

    use super::{ScopeKind, SymbolKind, SymbolTable};

    #[test]
    fn declarations_receive_stable_ids() {
        let mut table = SymbolTable::new();
        let program = table.program_scope();
        let first = table
            .declare(program, "first", SymbolKind::Function, Span::empty(1), None)
            .expect("first");
        let second = table
            .declare(
                program,
                "second",
                SymbolKind::Function,
                Span::empty(5),
                None,
            )
            .expect("second");
        assert_eq!(first.index(), 0);
        assert_eq!(second.index(), 1);
        assert_eq!(table.len(), 2);
    }

    #[test]
    fn duplicate_declarations_are_rejected_per_scope() {
        let mut table = SymbolTable::new();
        let program = table.program_scope();
        let first = table
            .declare(program, "x", SymbolKind::Function, Span::empty(0), None)
            .expect("first");
        let duplicate = table.declare(program, "x", SymbolKind::Function, Span::empty(9), None);
        assert_eq!(duplicate, Err(first));
    }

    #[test]
    fn lookup_walks_parent_scopes_and_shadowing_is_per_scope() {
        let mut table = SymbolTable::new();
        let program = table.program_scope();
        let function = table.new_scope(program, ScopeKind::Function);
        let outer = table
            .declare(function, "x", SymbolKind::Variable, Span::empty(10), None)
            .expect("outer");
        let block = table.new_scope(function, ScopeKind::Block);
        assert_eq!(table.lookup(block, "x"), Some(outer));

        let inner = table
            .declare(block, "x", SymbolKind::Variable, Span::empty(30), None)
            .expect("shadow");
        assert_ne!(inner, outer);
        assert_eq!(table.lookup(block, "x"), Some(inner));
    }

    #[test]
    fn unknown_names_are_not_resolved() {
        let table = SymbolTable::new();
        assert_eq!(table.lookup(table.program_scope(), "missing"), None);
    }
}
