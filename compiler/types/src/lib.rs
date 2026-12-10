//! Type-table preparation for the E Language compiler.
//!
//! M04.1 assigns a stable [`TypeId`] to every written type occurrence and keeps
//! the syntactic [`TypeRef`] pending semantic resolution. The actual semantic
//! type kinds (widths, strings, conversions, arithmetic) are **deliberately not
//! implemented** until the corresponding ADRs are approved.

use ec_ast::TypeRef;

/// A stable identifier for a type occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeId(u32);

impl TypeId {
    /// Numeric index, stable within one analysis.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// A type slot. M04.2 will resolve [`TypeSlot::PendingSyntax`] into semantic
/// types once the type-system decisions are approved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeSlot {
    /// Syntactically valid type reference awaiting semantic resolution.
    PendingSyntax(TypeRef),
}

/// Type table: deterministic, allocation-ordered slots.
#[derive(Debug, Clone, Default)]
pub struct TypeTable {
    slots: Vec<TypeSlot>,
}

impl TypeTable {
    /// Create an empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Allocate a stable ID for a written type.
    pub fn allocate(&mut self, syntax: TypeRef) -> TypeId {
        let id = TypeId(self.slots.len() as u32);
        self.slots.push(TypeSlot::PendingSyntax(syntax));
        id
    }

    /// Access a type slot.
    pub fn get(&self, id: TypeId) -> Option<&TypeSlot> {
        self.slots.get(id.index())
    }

    /// Number of allocated type slots.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// Whether no type slots exist.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use ec_ast::{TypeKind, TypeRef};
    use ec_diagnostics::Span;

    use super::{TypeId, TypeSlot, TypeTable};

    fn integer(span: Span) -> TypeRef {
        TypeRef {
            kind: TypeKind::Integer,
            span,
        }
    }

    #[test]
    fn ids_are_deterministic_and_stable() {
        let mut table = TypeTable::new();
        let first = table.allocate(integer(Span::new(0, 6)));
        let second = table.allocate(integer(Span::new(10, 16)));
        assert_eq!(first.index(), 0);
        assert_eq!(second.index(), 1);
        assert_eq!(table.len(), 2);
        assert!(!table.is_empty());
    }

    #[test]
    fn slots_keep_pending_syntax() {
        let mut table = TypeTable::new();
        let span = Span::new(3, 9);
        let id = table.allocate(integer(span));
        match table.get(id) {
            Some(TypeSlot::PendingSyntax(syntax)) => {
                assert_eq!(syntax.kind, TypeKind::Integer);
                assert_eq!(syntax.span, span);
            }
            other => panic!("expected pending syntax, got {other:?}"),
        }
        assert!(table.get(TypeId(0)).is_some());
    }

    #[test]
    fn out_of_range_ids_are_rejected() {
        let table = TypeTable::new();
        assert!(table.is_empty());
        assert!(table.get(TypeId(0)).is_none());
    }
}
