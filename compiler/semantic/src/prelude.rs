//! Approved ELib Prelude exports (ADR-017/018/019).
//!
//! This is export **metadata**, not arithmetic implementations. The E source
//! implementation lives in `elib/prelude/arithmetic.e`; M04.2 injects the
//! declarations into a dedicated prelude scope and type-checks calls against
//! these signatures. M05 will lower the actual source implementation.

use ec_types::Primitive;

/// One bilingual Prelude export.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PreludeExport {
    /// Canonical internal identity for tooling/documentation.
    pub canonical: &'static str,
    /// French public name (also the implementation name in the reference source).
    pub french: &'static str,
    /// English public name.
    pub english: &'static str,
    /// Parameter types (integer-only initial subset).
    pub params: [Primitive; 2],
    /// Return type.
    pub return_type: Primitive,
}

/// The approved initial integer Prelude.
pub(crate) const PRELUDE_EXPORTS: &[PreludeExport] = &[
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
