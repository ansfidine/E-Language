//! Semantic type representation for the E Language compiler (M04.2).
//!
//! Primitive types have canonical fixed IDs. Pointer types are interned, so
//! structurally identical pointer types share one ID. Function signatures use
//! the same stable IDs. An `Error` type allows recovery without diagnostic
//! cascades.

/// A stable identifier for a semantic type within one compilation session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeId(u32);

impl TypeId {
    /// Numeric index, stable within one analysis.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// The approved primitive types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Primitive {
    Byte,
    Short,
    Integer,
    Long,
    Decimal,
    Double,
    Boolean,
    Character,
    String,
    Void,
}

impl Primitive {
    /// All primitives in canonical ID order.
    pub const ALL: [Primitive; 10] = [
        Self::Byte,
        Self::Short,
        Self::Integer,
        Self::Long,
        Self::Decimal,
        Self::Double,
        Self::Boolean,
        Self::Character,
        Self::String,
        Self::Void,
    ];

    /// Canonical fixed index.
    pub const fn index(self) -> usize {
        match self {
            Self::Byte => 0,
            Self::Short => 1,
            Self::Integer => 2,
            Self::Long => 3,
            Self::Decimal => 4,
            Self::Double => 5,
            Self::Boolean => 6,
            Self::Character => 7,
            Self::String => 8,
            Self::Void => 9,
        }
    }

    /// Canonical English name used by tooling (diagnostics localize separately).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Byte => "byte",
            Self::Short => "short",
            Self::Integer => "integer",
            Self::Long => "long",
            Self::Decimal => "decimal",
            Self::Double => "double",
            Self::Boolean => "boolean",
            Self::Character => "character",
            Self::String => "string",
            Self::Void => "void",
        }
    }
}

/// Semantic type kinds. Compound types are interned by [`TypeTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeKind {
    Byte,
    Short,
    Integer,
    Long,
    Decimal,
    Double,
    Boolean,
    Character,
    String,
    Void,
    Pointer(TypeId),
    /// Error-recovery type; compatible with everything, never reported again.
    Error,
}

impl From<Primitive> for TypeKind {
    fn from(primitive: Primitive) -> Self {
        match primitive {
            Primitive::Byte => Self::Byte,
            Primitive::Short => Self::Short,
            Primitive::Integer => Self::Integer,
            Primitive::Long => Self::Long,
            Primitive::Decimal => Self::Decimal,
            Primitive::Double => Self::Double,
            Primitive::Boolean => Self::Boolean,
            Primitive::Character => Self::Character,
            Primitive::String => Self::String,
            Primitive::Void => Self::Void,
        }
    }
}

/// A function signature in terms of semantic types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionSignature {
    pub params: Vec<TypeId>,
    pub return_type: TypeId,
}

/// Interned semantic types with canonical primitive IDs.
#[derive(Debug, Clone)]
pub struct TypeTable {
    kinds: Vec<TypeKind>,
}

impl Default for TypeTable {
    fn default() -> Self {
        Self::new()
    }
}

impl TypeTable {
    /// Create the table with all primitives and the error type preallocated.
    pub fn new() -> Self {
        let mut kinds: Vec<TypeKind> = Primitive::ALL.iter().map(|p| TypeKind::from(*p)).collect();
        kinds.push(TypeKind::Error);
        Self { kinds }
    }

    /// Canonical ID of a primitive type.
    pub fn primitive(&self, primitive: Primitive) -> TypeId {
        TypeId(primitive.index() as u32)
    }

    /// Error-recovery type ID.
    pub fn error(&self) -> TypeId {
        TypeId((Primitive::ALL.len()) as u32)
    }

    /// Intern a pointer type; structurally equal pointers share one ID.
    pub fn pointer(&mut self, target: TypeId) -> TypeId {
        self.intern(TypeKind::Pointer(target))
    }

    /// Intern a type kind (or return the existing ID).
    pub fn intern(&mut self, kind: TypeKind) -> TypeId {
        if let Some(index) = self.kinds.iter().position(|existing| *existing == kind) {
            return TypeId(index as u32);
        }
        let id = TypeId(self.kinds.len() as u32);
        self.kinds.push(kind);
        id
    }

    /// Kind of a type ID.
    pub fn kind(&self, id: TypeId) -> Option<TypeKind> {
        self.kinds.get(id.index()).copied()
    }

    /// Number of distinct type IDs.
    pub fn len(&self) -> usize {
        self.kinds.len()
    }

    /// Whether no types exist (never true for a fresh table).
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty()
    }

    /// Whether the type is a signed/unsigned integer primitive.
    pub fn is_integer(&self, id: TypeId) -> bool {
        matches!(
            self.kind(id),
            Some(TypeKind::Byte | TypeKind::Short | TypeKind::Integer | TypeKind::Long)
        )
    }

    /// Whether the type is a floating-point primitive.
    pub fn is_float(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::Decimal | TypeKind::Double))
    }

    /// Whether the type participates in arithmetic.
    pub fn is_numeric(&self, id: TypeId) -> bool {
        self.is_integer(id) || self.is_float(id)
    }

    /// Whether the type is a pointer.
    pub fn is_pointer(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::Pointer(_)))
    }

    /// Pointer target, if the type is a pointer.
    pub fn pointer_target(&self, id: TypeId) -> Option<TypeId> {
        match self.kind(id) {
            Some(TypeKind::Pointer(target)) => Some(target),
            _ => None,
        }
    }

    /// Whether the type is `void`.
    pub fn is_void(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::Void))
    }

    /// Whether the type is the error-recovery type.
    pub fn is_error(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::Error))
    }

    /// Inclusive integer range for integer primitives.
    pub fn integer_bounds(&self, id: TypeId) -> Option<(i128, i128)> {
        match self.kind(id) {
            Some(TypeKind::Byte) => Some((0, u8::MAX as i128)),
            Some(TypeKind::Short) => Some((i16::MIN as i128, i16::MAX as i128)),
            Some(TypeKind::Integer) => Some((i32::MIN as i128, i32::MAX as i128)),
            Some(TypeKind::Long) => Some((i64::MIN as i128, i64::MAX as i128)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FunctionSignature, Primitive, TypeKind, TypeTable};

    #[test]
    fn primitive_ids_are_canonical() {
        let table = TypeTable::new();
        assert_eq!(table.primitive(Primitive::Byte).index(), 0);
        assert_eq!(table.primitive(Primitive::Integer).index(), 2);
        assert_eq!(table.primitive(Primitive::Void).index(), 9);
        assert_eq!(
            table.kind(table.primitive(Primitive::Integer)),
            Some(TypeKind::Integer)
        );
        assert_eq!(table.error().index(), 10);
        assert!(table.is_error(table.error()));
    }

    #[test]
    fn pointers_are_interned_structurally() {
        let mut table = TypeTable::new();
        let integer = table.primitive(Primitive::Integer);
        let first = table.pointer(integer);
        let second = table.pointer(integer);
        assert_eq!(first, second);
        assert!(table.is_pointer(first));
        assert_eq!(table.pointer_target(first), Some(integer));

        let nested = table.pointer(first);
        let inner_pointer = table.pointer(integer);
        let nested_again = table.pointer(inner_pointer);
        assert_eq!(nested, nested_again);
        assert_eq!(table.pointer_target(nested), Some(first));
    }

    #[test]
    fn integer_ranges_are_fixed() {
        let table = TypeTable::new();
        assert_eq!(
            table.integer_bounds(table.primitive(Primitive::Byte)),
            Some((0, 255))
        );
        assert_eq!(
            table.integer_bounds(table.primitive(Primitive::Short)),
            Some((-32768, 32767))
        );
        assert_eq!(
            table.integer_bounds(table.primitive(Primitive::Integer)),
            Some((-2147483648, 2147483647))
        );
        assert_eq!(
            table.integer_bounds(table.primitive(Primitive::Long)),
            Some((-9223372036854775808, 9223372036854775807))
        );
        assert!(table
            .integer_bounds(table.primitive(Primitive::Decimal))
            .is_none());
    }

    #[test]
    fn numeric_categories_are_classified() {
        let table = TypeTable::new();
        assert!(table.is_integer(table.primitive(Primitive::Long)));
        assert!(table.is_float(table.primitive(Primitive::Decimal)));
        assert!(table.is_numeric(table.primitive(Primitive::Double)));
        assert!(!table.is_numeric(table.primitive(Primitive::Boolean)));
        assert!(table.is_void(table.primitive(Primitive::Void)));
    }

    #[test]
    fn signatures_hold_semantic_types() {
        let table = TypeTable::new();
        let signature = FunctionSignature {
            params: vec![
                table.primitive(Primitive::Integer),
                table.primitive(Primitive::Integer),
            ],
            return_type: table.primitive(Primitive::Integer),
        };
        assert_eq!(signature.params.len(), 2);
        assert!(table.is_integer(signature.return_type));
    }
}
