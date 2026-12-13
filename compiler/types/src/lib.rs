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

/// Stable nominal structure identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StructId(u32);

impl StructId {
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Canonical runtime identity for one semantic type within a compilation.
///
/// This is deliberately **not** a hash of a textual type signature. It is a
/// dense, collision-free value derived from the interned [`TypeId`] and is used
/// only for generated-program allocation bookkeeping. It is not a cross-module,
/// cross-compilation or ABI-stable identity. Zero is reserved for "no type".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeIdentity(u64);

impl TypeIdentity {
    /// Reserved identity used by the runtime for "no allocation type".
    pub const NONE: Self = Self(0);

    /// Numeric value emitted into generated C.
    pub const fn raw(self) -> u64 {
        self.0
    }

    /// Dense zero-based index (`raw - 1`), useful for tests and diagnostics.
    pub const fn index(self) -> u64 {
        self.0.saturating_sub(1)
    }
}

/// One structure field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructField {
    pub name: String,
    pub ty: TypeId,
}

/// Nominal structure definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructInfo {
    pub id: StructId,
    pub name: String,
    pub fields: Vec<StructField>,
}

/// Conservative native aggregate footprint limit (alignment/padding included).
pub const MAX_AGGREGATE_BYTES: usize = 64 * 1024;

/// Maximum by-value structure nesting accepted by layout analysis.
pub const MAX_STRUCTURE_NESTING: usize = 64;

/// Authoritative pointer size for every supported native target (64-bit).
pub const NATIVE_POINTER_BYTES: usize = 8;

/// Authoritative pointer alignment for every supported native target.
pub const NATIVE_POINTER_ALIGNMENT: usize = 8;

/// Authoritative `size_t` size for every supported native target.
pub const NATIVE_SIZE_BYTES: usize = 8;

/// Authoritative `size_t` alignment for every supported native target.
pub const NATIVE_SIZE_ALIGNMENT: usize = 8;

/// Authoritative size of the E Language string representation.
///
/// The representation is `{ const char *data; size_t length; }`, so it is
/// exactly two native 64-bit fields.
pub const NATIVE_STRING_BYTES: usize = 16;

/// Authoritative alignment of the E Language string representation.
pub const NATIVE_STRING_ALIGNMENT: usize = 8;

// The compiler's semantic layout is fixed to the approved 64-bit native ABI.
// Compiling the compiler itself on an unsupported host is a hard, controlled
// failure rather than a silent semantic change (DO012 §4).
#[cfg(not(target_pointer_width = "64"))]
compile_error!("E Language supports only 64-bit native targets with 8-byte pointers and size_t");

const _: () = assert!(std::mem::size_of::<usize>() == NATIVE_SIZE_BYTES);
const _: () = assert!(std::mem::align_of::<usize>() == NATIVE_SIZE_ALIGNMENT);

/// Native size and alignment of a type under the supported C17 ABIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeLayout {
    pub size: usize,
    pub alignment: usize,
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
    /// Fixed-size array: element type and positive element count.
    Array(TypeId, usize),
    /// Restricted compiler-assisted dynamic array descriptor for one element type.
    DynamicArray(TypeId),
    /// Nominal structure type.
    Struct(StructId),
    /// Error-recovery type; compatible with everything, never reported again.
    Error,
    /// Opaque native file resource descriptor. Never a raw OS handle.
    File,
    /// Restricted file-mode value. Only approved constants are constructible.
    FileMode,
    /// Restricted file-operation status value.
    FileStatus,
    /// Explicitly owned dynamic UTF-8 text descriptor.
    DynamicString,
    /// Restricted mathematical-operation status value.
    MathStatus,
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
    structures: Vec<StructInfo>,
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
        kinds.push(TypeKind::File);
        kinds.push(TypeKind::FileMode);
        kinds.push(TypeKind::FileStatus);
        kinds.push(TypeKind::DynamicString);
        kinds.push(TypeKind::MathStatus);
        Self {
            kinds,
            structures: Vec::new(),
        }
    }

    /// Canonical ID of a primitive type.
    pub fn primitive(&self, primitive: Primitive) -> TypeId {
        TypeId(primitive.index() as u32)
    }

    /// Error-recovery type ID.
    pub fn error(&self) -> TypeId {
        TypeId((Primitive::ALL.len()) as u32)
    }

    /// Opaque native file resource type.
    pub fn file(&self) -> TypeId {
        TypeId((Primitive::ALL.len() + 1) as u32)
    }

    /// Restricted file-mode type.
    pub fn file_mode(&self) -> TypeId {
        TypeId((Primitive::ALL.len() + 2) as u32)
    }

    /// Restricted file-status type.
    pub fn file_status(&self) -> TypeId {
        TypeId((Primitive::ALL.len() + 3) as u32)
    }

    /// Explicitly owned dynamic UTF-8 text type.
    pub fn dynamic_string(&self) -> TypeId {
        TypeId((Primitive::ALL.len() + 4) as u32)
    }

    /// Restricted mathematical-operation status type.
    pub fn math_status(&self) -> TypeId {
        TypeId((Primitive::ALL.len() + 5) as u32)
    }

    /// Intern a pointer type; structurally equal pointers share one ID.
    pub fn pointer(&mut self, target: TypeId) -> TypeId {
        self.intern(TypeKind::Pointer(target))
    }

    /// Intern a fixed-size array type; equal element/length pairs share one ID.
    pub fn array(&mut self, element: TypeId, length: usize) -> TypeId {
        self.intern(TypeKind::Array(element, length))
    }

    /// Intern a restricted dynamic-array descriptor type.
    pub fn dynamic_array(&mut self, element: TypeId) -> TypeId {
        self.intern(TypeKind::DynamicArray(element))
    }

    /// Dynamic-array element type, if the type is a dynamic array.
    pub fn dynamic_array_element(&self, id: TypeId) -> Option<TypeId> {
        match self.kind(id) {
            Some(TypeKind::DynamicArray(element)) => Some(element),
            _ => None,
        }
    }

    /// Whether the type is a dynamic-array descriptor.
    pub fn is_dynamic_array(&self, id: TypeId) -> bool {
        self.dynamic_array_element(id).is_some()
    }

    /// Whether a type contains a dynamic-array descriptor anywhere. This is
    /// used to reject descriptors inside signatures, fields and storage.
    pub fn contains_dynamic_array(&self, id: TypeId) -> bool {
        let mut seen: std::collections::HashSet<TypeId> = std::collections::HashSet::new();
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            if !seen.insert(current) {
                continue;
            }
            match self.kind(current) {
                Some(TypeKind::DynamicArray(_)) => return true,
                Some(TypeKind::Pointer(target)) | Some(TypeKind::Array(target, _)) => {
                    stack.push(target);
                }
                Some(TypeKind::Struct(struct_id)) => {
                    if let Some(structure) = self.structure_info(struct_id) {
                        for field in &structure.fields {
                            stack.push(field.ty);
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Whether the type is the opaque file resource.
    pub fn is_file(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::File))
    }

    /// Whether the type is the restricted file-mode value.
    pub fn is_file_mode(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::FileMode))
    }

    /// Whether the type is the restricted file-status value.
    pub fn is_file_status(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::FileStatus))
    }

    /// Whether the type is the restricted mathematical status value.
    pub fn is_math_status(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::MathStatus))
    }

    /// Whether a type stores a file resource by value anywhere.
    pub fn contains_file(&self, id: TypeId) -> bool {
        self.contains_file_inner(id, false)
    }

    /// Whether a type stores or points at a file resource anywhere.
    pub fn contains_file_reference(&self, id: TypeId) -> bool {
        self.contains_file_inner(id, true)
    }

    fn contains_file_inner(&self, id: TypeId, include_pointers: bool) -> bool {
        let mut seen = std::collections::HashSet::new();
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            if !seen.insert(current) {
                continue;
            }
            match self.kind(current) {
                Some(TypeKind::File) => return true,
                Some(TypeKind::Pointer(target)) => {
                    if include_pointers {
                        stack.push(target);
                    }
                }
                Some(TypeKind::Array(element, _)) | Some(TypeKind::DynamicArray(element)) => {
                    stack.push(element)
                }
                Some(TypeKind::Struct(struct_id)) => {
                    if let Some(structure) = self.structure_info(struct_id) {
                        for field in &structure.fields {
                            stack.push(field.ty);
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Whether the type is explicitly owned dynamic text.
    pub fn is_dynamic_string(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::DynamicString))
    }

    /// Whether a type stores a dynamic string by value anywhere.
    pub fn contains_dynamic_string(&self, id: TypeId) -> bool {
        self.contains_dynamic_string_inner(id, false)
    }

    /// Whether a type stores or points at dynamic text anywhere.
    pub fn contains_dynamic_string_reference(&self, id: TypeId) -> bool {
        self.contains_dynamic_string_inner(id, true)
    }

    fn contains_dynamic_string_inner(&self, id: TypeId, include_pointers: bool) -> bool {
        let mut seen = std::collections::HashSet::new();
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            if !seen.insert(current) {
                continue;
            }
            match self.kind(current) {
                Some(TypeKind::DynamicString) => return true,
                Some(TypeKind::Pointer(target)) => {
                    if include_pointers {
                        stack.push(target);
                    }
                }
                Some(TypeKind::Array(element, _)) | Some(TypeKind::DynamicArray(element)) => {
                    stack.push(element)
                }
                Some(TypeKind::Struct(struct_id)) => {
                    if let Some(structure) = self.structure_info(struct_id) {
                        for field in &structure.fields {
                            stack.push(field.ty);
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Intern a nominal structure type.
    pub fn structure(&mut self, id: StructId) -> TypeId {
        self.intern(TypeKind::Struct(id))
    }

    /// Predeclare a nominal structure with an empty field list.
    ///
    /// Multi-stage resolution uses this to make recursive pointer references
    /// visible before any structure's fields are resolved.
    pub fn add_structure_shell(&mut self, name: impl Into<String>) -> StructId {
        let id = StructId(self.structures.len() as u32);
        self.structures.push(StructInfo {
            id,
            name: name.into(),
            fields: Vec::new(),
        });
        id
    }

    /// Install resolved fields for a predeclared structure.
    pub fn set_structure_fields(&mut self, id: StructId, fields: Vec<StructField>) -> bool {
        match self.structures.get_mut(id.index()) {
            Some(structure) => {
                structure.fields = fields;
                true
            }
            None => false,
        }
    }

    /// Define a new nominal structure. The caller must validate names/fields.
    pub fn add_structure(&mut self, name: impl Into<String>, fields: Vec<StructField>) -> StructId {
        let id = self.add_structure_shell(name);
        let _ = self.set_structure_fields(id, fields);
        id
    }

    /// All structure definitions in declaration order.
    pub fn structures(&self) -> &[StructInfo] {
        &self.structures
    }

    /// Read-only TypeId for a structure definition.
    pub fn structure_type_id(&self, id: StructId) -> Option<TypeId> {
        self.kinds
            .iter()
            .position(|kind| *kind == TypeKind::Struct(id))
            .map(|index| TypeId(index as u32))
    }

    /// All interned fixed-array types.
    pub fn array_types(&self) -> Vec<(TypeId, TypeId, usize)> {
        self.kinds
            .iter()
            .enumerate()
            .filter_map(|(index, kind)| match kind {
                TypeKind::Array(element, length) => Some((TypeId(index as u32), *element, *length)),
                _ => None,
            })
            .collect()
    }

    /// Look up a structure definition.
    pub fn structure_info(&self, id: StructId) -> Option<&StructInfo> {
        self.structures.get(id.index())
    }

    /// Find a structure by source name.
    pub fn structure_by_name(&self, name: &str) -> Option<&StructInfo> {
        self.structures
            .iter()
            .find(|structure| structure.name == name)
    }

    /// Field lookup by source name.
    pub fn struct_field(&self, id: StructId, name: &str) -> Option<(usize, &StructField)> {
        self.structure_info(id)?
            .fields
            .iter()
            .enumerate()
            .find(|(_, field)| field.name == name)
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

    /// Canonical runtime identity for an interned type.
    ///
    /// The identity is exact and collision-free within one compilation. Hash
    /// values may be used for lookup acceleration elsewhere, but hash equality
    /// is never treated as semantic type equality.
    pub fn identity(&self, id: TypeId) -> TypeIdentity {
        TypeIdentity(id.index() as u64 + 1)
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

    /// Array element/count, if the type is an array.
    pub fn array_info(&self, id: TypeId) -> Option<(TypeId, usize)> {
        match self.kind(id) {
            Some(TypeKind::Array(element, length)) => Some((element, length)),
            _ => None,
        }
    }

    /// Whether the type is a fixed array.
    pub fn is_array(&self, id: TypeId) -> bool {
        matches!(self.kind(id), Some(TypeKind::Array(_, _)))
    }

    /// Structure identity, if the type is a structure.
    pub fn struct_id(&self, id: TypeId) -> Option<StructId> {
        match self.kind(id) {
            Some(TypeKind::Struct(id)) => Some(id),
            _ => None,
        }
    }

    /// Whether the type is a structure.
    pub fn is_struct(&self, id: TypeId) -> bool {
        self.struct_id(id).is_some()
    }

    /// Whether the type is an aggregate (array or structure).
    pub fn is_aggregate(&self, id: TypeId) -> bool {
        self.is_array(id) || self.is_struct(id)
    }

    /// Native size/alignment using the supported C17 ABI rules.
    ///
    /// Primitive widths are fixed. Strings are `{pointer, size_t}`. Structures
    /// use declaration order and natural alignment; arrays are contiguous.
    /// Checked arithmetic and a nesting limit prevent pathological layouts.
    pub fn native_layout(&self, id: TypeId) -> Option<NativeLayout> {
        self.native_layout_inner(id, 0)
    }

    fn native_layout_inner(&self, id: TypeId, depth: usize) -> Option<NativeLayout> {
        if depth > MAX_STRUCTURE_NESTING {
            return None;
        }
        match self.kind(id)? {
            TypeKind::Byte | TypeKind::Boolean => Some(NativeLayout {
                size: 1,
                alignment: 1,
            }),
            TypeKind::Short => Some(NativeLayout {
                size: 2,
                alignment: 2,
            }),
            TypeKind::Integer | TypeKind::Decimal | TypeKind::Character => Some(NativeLayout {
                size: 4,
                alignment: 4,
            }),
            TypeKind::Long | TypeKind::Double => Some(NativeLayout {
                size: 8,
                alignment: 8,
            }),
            TypeKind::Pointer(_) => Some(NativeLayout {
                size: NATIVE_POINTER_BYTES,
                alignment: NATIVE_POINTER_ALIGNMENT,
            }),
            TypeKind::String => Some(NativeLayout {
                size: NATIVE_STRING_BYTES,
                alignment: NATIVE_STRING_ALIGNMENT,
            }),
            TypeKind::DynamicArray(_) => Some(NativeLayout {
                size: 24,
                alignment: 8,
            }),
            TypeKind::File => Some(NativeLayout {
                size: 24,
                alignment: 8,
            }),
            TypeKind::FileMode | TypeKind::FileStatus | TypeKind::MathStatus => {
                Some(NativeLayout {
                    size: 4,
                    alignment: 4,
                })
            }
            TypeKind::DynamicString => Some(NativeLayout {
                size: 40,
                alignment: 8,
            }),
            TypeKind::Void | TypeKind::Error => None,
            TypeKind::Array(element, length) => {
                let layout = self.native_layout_inner(element, depth + 1)?;
                Some(NativeLayout {
                    size: layout.size.checked_mul(length)?,
                    alignment: layout.alignment,
                })
            }
            TypeKind::Struct(struct_id) => self.structure_layout_inner(struct_id, depth + 1),
        }
    }

    /// Native layout of a nominal structure.
    pub fn structure_layout(&self, struct_id: StructId) -> Option<NativeLayout> {
        self.structure_layout_inner(struct_id, 0)
    }

    fn structure_layout_inner(&self, struct_id: StructId, depth: usize) -> Option<NativeLayout> {
        if depth > MAX_STRUCTURE_NESTING {
            return None;
        }
        let structure = self.structure_info(struct_id)?;
        let mut offset = 0usize;
        let mut alignment = 1usize;
        for field in &structure.fields {
            let field_layout = self.native_layout_inner(field.ty, depth + 1)?;
            let aligned = align_up(offset, field_layout.alignment)?;
            offset = aligned.checked_add(field_layout.size)?;
            alignment = alignment.max(field_layout.alignment);
        }
        Some(NativeLayout {
            size: align_up(offset, alignment)?,
            alignment,
        })
    }

    /// Native field offsets for a structure, matching [`Self::native_layout`].
    pub fn struct_field_offsets(&self, struct_id: StructId) -> Option<Vec<usize>> {
        let structure = self.structure_info(struct_id)?;
        let mut offset = 0usize;
        let mut offsets = Vec::with_capacity(structure.fields.len());
        for field in &structure.fields {
            let layout = self.native_layout(field.ty)?;
            let aligned = align_up(offset, layout.alignment)?;
            offsets.push(aligned);
            offset = aligned.checked_add(layout.size)?;
        }
        Some(offsets)
    }

    /// Native footprint used for implementation limits.
    pub fn aggregate_size(&self, id: TypeId) -> Option<usize> {
        self.native_layout(id).map(|layout| layout.size)
    }

    /// Whether an aggregate contains a pointer anywhere in its layout.
    pub fn contains_pointer(&self, id: TypeId) -> bool {
        self.contains_pointer_inner(id, 0)
    }

    fn contains_pointer_inner(&self, id: TypeId, depth: usize) -> bool {
        if depth > MAX_STRUCTURE_NESTING {
            return false;
        }
        match self.kind(id) {
            Some(TypeKind::Pointer(_)) => true,
            Some(TypeKind::DynamicArray(_)) => true,
            Some(TypeKind::Array(element, _)) => self.contains_pointer_inner(element, depth + 1),
            Some(TypeKind::Struct(struct_id)) => self
                .structure_info(struct_id)
                .map(|structure| {
                    structure
                        .fields
                        .iter()
                        .any(|field| self.contains_pointer_inner(field.ty, depth + 1))
                })
                .unwrap_or(false),
            _ => false,
        }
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

fn align_up(offset: usize, alignment: usize) -> Option<usize> {
    let remainder = offset % alignment;
    if remainder == 0 {
        Some(offset)
    } else {
        offset.checked_add(alignment - remainder)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FunctionSignature, NativeLayout, Primitive, StructField, TypeIdentity, TypeKind, TypeTable,
        NATIVE_POINTER_ALIGNMENT, NATIVE_POINTER_BYTES, NATIVE_SIZE_ALIGNMENT, NATIVE_SIZE_BYTES,
        NATIVE_STRING_ALIGNMENT, NATIVE_STRING_BYTES,
    };

    #[test]
    fn authoritative_native_layout_matches_the_approved_abi() {
        let table = TypeTable::new();
        let cases = [
            (Primitive::Byte, 1, 1),
            (Primitive::Short, 2, 2),
            (Primitive::Integer, 4, 4),
            (Primitive::Long, 8, 8),
            (Primitive::Decimal, 4, 4),
            (Primitive::Double, 8, 8),
            (Primitive::Character, 4, 4),
            (Primitive::Boolean, 1, 1),
            (
                Primitive::String,
                NATIVE_STRING_BYTES,
                NATIVE_STRING_ALIGNMENT,
            ),
        ];
        for (primitive, size, alignment) in cases {
            assert_eq!(
                table.native_layout(table.primitive(primitive)),
                Some(NativeLayout { size, alignment }),
                "{}",
                primitive.name()
            );
        }
        assert_eq!(NATIVE_POINTER_BYTES, 8);
        assert_eq!(NATIVE_POINTER_ALIGNMENT, 8);
        assert_eq!(NATIVE_SIZE_BYTES, 8);
        assert_eq!(NATIVE_SIZE_ALIGNMENT, 8);
        assert_eq!(NATIVE_STRING_BYTES, 16);
        assert_eq!(NATIVE_STRING_ALIGNMENT, 8);
    }

    #[test]
    fn runtime_identities_are_exact_and_nominal() {
        let mut table = TypeTable::new();
        let integer = table.primitive(Primitive::Integer);
        let first = table.add_structure(
            "First",
            vec![StructField {
                name: "value".to_string(),
                ty: integer,
            }],
        );
        let second = table.add_structure(
            "Second",
            vec![StructField {
                name: "value".to_string(),
                ty: integer,
            }],
        );
        let first_ty = table.structure(first);
        let second_ty = table.structure(second);
        assert_eq!(table.identity(integer).index(), integer.index() as u64);
        assert_ne!(table.identity(first_ty), table.identity(second_ty));
        assert_ne!(table.identity(first_ty), TypeIdentity::NONE);
        assert_eq!(table.identity(integer).raw(), 3);
        assert_eq!(table.identity(integer).index(), 2);
    }

    #[test]
    fn runtime_identity_does_not_expand_recursive_or_deep_types() {
        let mut table = TypeTable::new();
        let integer = table.primitive(Primitive::Integer);
        let integer_pointer = table.pointer(integer);
        let node = table.add_structure(
            "Node",
            vec![
                StructField {
                    name: "value".to_string(),
                    ty: integer,
                },
                StructField {
                    name: "next".to_string(),
                    ty: integer_pointer,
                },
            ],
        );
        let node_ty = table.structure(node);
        let mut cursor = table.pointer(node_ty);
        for _ in 0..1024 {
            cursor = table.pointer(cursor);
        }
        let identity = table.identity(cursor);
        assert_eq!(identity, table.identity(cursor));
        assert_ne!(identity, table.identity(node_ty));
    }

    #[test]
    fn pointer_and_string_layout_does_not_depend_on_host_pointer_width() {
        let mut table = TypeTable::new();
        let integer = table.primitive(Primitive::Integer);
        let pointer = table.pointer(integer);
        assert_eq!(
            table.native_layout(pointer),
            Some(NativeLayout {
                size: 8,
                alignment: 8
            })
        );
        assert_eq!(
            table.native_layout(table.primitive(Primitive::String)),
            Some(NativeLayout {
                size: 16,
                alignment: 8
            })
        );
    }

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
        assert_eq!(table.file().index(), 11);
        assert_eq!(table.file_mode().index(), 12);
        assert_eq!(table.file_status().index(), 13);
        assert_eq!(table.dynamic_string().index(), 14);
        assert!(table.is_error(table.error()));
        assert!(table.is_file(table.file()));
        assert!(table.is_dynamic_string(table.dynamic_string()));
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
    fn native_layout_accounts_for_padding_and_nesting() {
        let mut table = TypeTable::new();
        let byte = table.primitive(Primitive::Byte);
        let short = table.primitive(Primitive::Short);
        let integer = table.primitive(Primitive::Integer);
        let mixed = table.add_structure(
            "Mixed",
            vec![
                StructField {
                    name: "first".to_string(),
                    ty: byte,
                },
                StructField {
                    name: "second".to_string(),
                    ty: integer,
                },
                StructField {
                    name: "third".to_string(),
                    ty: short,
                },
            ],
        );
        let layout = table.structure_layout(mixed).expect("layout");
        assert_eq!(layout.size, 12);
        assert_eq!(layout.alignment, 4);
        assert_eq!(table.struct_field_offsets(mixed), Some(vec![0, 4, 8]));
        let mixed_ty = table.structure(mixed);
        let array = table.array(mixed_ty, 3);
        assert_eq!(table.aggregate_size(array), Some(36));

        let mixed_ty = table.structure(mixed);
        let nested = table.add_structure(
            "Nested",
            vec![
                StructField {
                    name: "inner".to_string(),
                    ty: mixed_ty,
                },
                StructField {
                    name: "tail".to_string(),
                    ty: byte,
                },
            ],
        );
        let nested_layout = table.structure_layout(nested).expect("nested layout");
        assert_eq!(nested_layout.size, 16);
        assert_eq!(table.struct_field_offsets(nested), Some(vec![0, 12]));
        assert_eq!(
            table.aggregate_size(table.primitive(Primitive::String)),
            Some(16)
        );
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
