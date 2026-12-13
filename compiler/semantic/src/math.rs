//! Approved DO023 mathematical module vocabulary, operations and statuses.

use ec_lexer::LanguageMode;

/// Canonical module identity.
pub const MATH_MODULE_CANONICAL: &str = "elib.math";

/// Binary32 bit patterns for the approved constants.
pub const MATH_PI_BITS: u32 = 0x4049_0FDB;
pub const MATH_E_BITS: u32 = 0x402D_F854;

/// Compiler-known mathematical constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathConstant {
    Pi,
    E,
}

impl MathConstant {
    pub const ALL: [MathConstant; 2] = [Self::Pi, Self::E];

    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Pi => "elib.math.pi",
            Self::E => "elib.math.e",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Pi => "MathPi",
            Self::E => "MathE",
        }
    }

    pub const fn bits(self) -> u32 {
        match self {
            Self::Pi => MATH_PI_BITS,
            Self::E => MATH_E_BITS,
        }
    }

    pub fn value(self) -> f32 {
        f32::from_bits(self.bits())
    }
}

/// Restricted mathematical status values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathStatus {
    Success = 0,
    DomainError = 1,
    Overflow = 2,
    PoleError = 3,
    InvalidValue = 4,
}

impl MathStatus {
    pub const ALL: [MathStatus; 5] = [
        Self::Success,
        Self::DomainError,
        Self::Overflow,
        Self::PoleError,
        Self::InvalidValue,
    ];

    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Success => "elib.math.status.success",
            Self::DomainError => "elib.math.status.domain-error",
            Self::Overflow => "elib.math.status.overflow",
            Self::PoleError => "elib.math.status.pole-error",
            Self::InvalidValue => "elib.math.status.invalid-value",
        }
    }

    pub const fn french_name(self) -> &'static str {
        match self {
            Self::Success => "MathSucces",
            Self::DomainError => "MathErreurDomaine",
            Self::Overflow => "MathDebordement",
            Self::PoleError => "MathErreurPole",
            Self::InvalidValue => "MathValeurInvalide",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Success => "MathSuccess",
            Self::DomainError => "MathDomainError",
            Self::Overflow => "MathOverflow",
            Self::PoleError => "MathPoleError",
            Self::InvalidValue => "MathInvalidValue",
        }
    }

    pub const fn name(self, language: LanguageMode) -> &'static str {
        match language {
            LanguageMode::French => self.french_name(),
            LanguageMode::English => self.english_name(),
        }
    }

    pub const fn value(self) -> i32 {
        self as i32
    }
}

/// Approved mathematical operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathOperation {
    Abs,
    Min,
    Max,
    Pow,
    Sqrt,
    Round,
    Floor,
    Ceil,
    Sin,
    Cos,
    Tan,
    Log,
    Log10,
    Exp,
    TryAbs,
    TryPow,
    TrySqrt,
    TryTan,
    TryLog,
    TryLog10,
    TryExp,
}

impl MathOperation {
    pub const ALL: [MathOperation; 21] = [
        Self::Abs,
        Self::Min,
        Self::Max,
        Self::Pow,
        Self::Sqrt,
        Self::Round,
        Self::Floor,
        Self::Ceil,
        Self::Sin,
        Self::Cos,
        Self::Tan,
        Self::Log,
        Self::Log10,
        Self::Exp,
        Self::TryAbs,
        Self::TryPow,
        Self::TrySqrt,
        Self::TryTan,
        Self::TryLog,
        Self::TryLog10,
        Self::TryExp,
    ];

    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Abs => "elib.math.abs",
            Self::Min => "elib.math.min",
            Self::Max => "elib.math.max",
            Self::Pow => "elib.math.pow",
            Self::Sqrt => "elib.math.sqrt",
            Self::Round => "elib.math.round",
            Self::Floor => "elib.math.floor",
            Self::Ceil => "elib.math.ceil",
            Self::Sin => "elib.math.sin",
            Self::Cos => "elib.math.cos",
            Self::Tan => "elib.math.tan",
            Self::Log => "elib.math.log",
            Self::Log10 => "elib.math.log10",
            Self::Exp => "elib.math.exp",
            Self::TryAbs => "elib.math.try-abs",
            Self::TryPow => "elib.math.try-pow",
            Self::TrySqrt => "elib.math.try-sqrt",
            Self::TryTan => "elib.math.try-tan",
            Self::TryLog => "elib.math.try-log",
            Self::TryLog10 => "elib.math.try-log10",
            Self::TryExp => "elib.math.try-exp",
        }
    }

    pub const fn french_name(self) -> &'static str {
        match self {
            Self::Abs => "MathAbsolu",
            Self::Min => "MathMinimum",
            Self::Max => "MathMaximum",
            Self::Pow => "MathPuissance",
            Self::Sqrt => "MathRacine",
            Self::Round => "MathArrondir",
            Self::Floor => "MathPlancher",
            Self::Ceil => "MathPlafond",
            Self::Sin => "MathSinus",
            Self::Cos => "MathCosinus",
            Self::Tan => "MathTangente",
            Self::Log => "MathLogarithme",
            Self::Log10 => "MathLogarithme10",
            Self::Exp => "MathExponentielle",
            Self::TryAbs => "MathEssayerAbsolu",
            Self::TryPow => "MathEssayerPuissance",
            Self::TrySqrt => "MathEssayerRacine",
            Self::TryTan => "MathEssayerTangente",
            Self::TryLog => "MathEssayerLogarithme",
            Self::TryLog10 => "MathEssayerLogarithme10",
            Self::TryExp => "MathEssayerExponentielle",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Abs => "MathAbs",
            Self::Min => "MathMin",
            Self::Max => "MathMax",
            Self::Pow => "MathPow",
            Self::Sqrt => "MathSqrt",
            Self::Round => "MathRound",
            Self::Floor => "MathFloor",
            Self::Ceil => "MathCeil",
            Self::Sin => "MathSin",
            Self::Cos => "MathCos",
            Self::Tan => "MathTan",
            Self::Log => "MathLog",
            Self::Log10 => "MathLog10",
            Self::Exp => "MathExp",
            Self::TryAbs => "MathTryAbs",
            Self::TryPow => "MathTryPow",
            Self::TrySqrt => "MathTrySqrt",
            Self::TryTan => "MathTryTan",
            Self::TryLog => "MathTryLog",
            Self::TryLog10 => "MathTryLog10",
            Self::TryExp => "MathTryExp",
        }
    }

    pub const fn name(self, language: LanguageMode) -> &'static str {
        match language {
            LanguageMode::French => self.french_name(),
            LanguageMode::English => self.english_name(),
        }
    }

    pub const fn is_advanced(self) -> bool {
        matches!(
            self,
            Self::TryAbs
                | Self::TryPow
                | Self::TrySqrt
                | Self::TryTan
                | Self::TryLog
                | Self::TryLog10
                | Self::TryExp
        )
    }

    pub const fn is_numeric_dispatch(self) -> bool {
        matches!(self, Self::Abs | Self::Min | Self::Max | Self::TryAbs)
    }

    pub const fn argument_count(self) -> usize {
        match self {
            Self::Abs
            | Self::Sqrt
            | Self::Round
            | Self::Floor
            | Self::Ceil
            | Self::Sin
            | Self::Cos
            | Self::Tan
            | Self::Log
            | Self::Log10
            | Self::Exp => 1,
            Self::Min
            | Self::Max
            | Self::Pow
            | Self::TrySqrt
            | Self::TryTan
            | Self::TryLog
            | Self::TryLog10
            | Self::TryExp => 2,
            Self::TryAbs => 2,
            Self::TryPow => 3,
        }
    }
}

/// Resolve an exact approved mathematical operation spelling.
pub fn operation(name: &str, language: LanguageMode) -> Option<MathOperation> {
    MathOperation::ALL
        .iter()
        .copied()
        .find(|operation| operation.name(language) == name)
}

/// Status type spelling.
pub const fn status_type_name(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => "StatutMath",
        LanguageMode::English => "MathStatus",
    }
}
