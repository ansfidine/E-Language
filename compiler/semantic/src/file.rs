//! Restricted ELib file-resource vocabulary and canonical operation identities.
//!
//! These names are library-resolved after an explicit `fichier.eh`/`file.eh`
//! import. They are not global keywords and do not introduce general enums.

use ec_lexer::LanguageMode;

/// Approved advanced file operations. The beginner path helper remains
/// `ecrire`/`write` and is represented separately in HIR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileOperation {
    Init,
    Open,
    Close,
    Write,
    Exists,
    Size,
    Read,
    End,
}

impl FileOperation {
    pub const ALL: [FileOperation; 8] = [
        Self::Init,
        Self::Open,
        Self::Close,
        Self::Write,
        Self::Exists,
        Self::Size,
        Self::Read,
        Self::End,
    ];

    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Init => "elib.file.init",
            Self::Open => "elib.file.open",
            Self::Close => "elib.file.close",
            Self::Write => "elib.file.resource-write",
            Self::Exists => "elib.file.exists",
            Self::Size => "elib.file.size",
            Self::Read => "elib.file.read",
            Self::End => "elib.file.end",
        }
    }

    pub const fn french_name(self) -> &'static str {
        match self {
            Self::Init => "FichierInitialiser",
            Self::Open => "FichierOuvrir",
            Self::Close => "FichierFermer",
            Self::Write => "FichierEcrire",
            Self::Exists => "FichierExiste",
            Self::Size => "FichierTaille",
            Self::Read => "FichierLire",
            Self::End => "FichierFin",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Init => "FileInit",
            Self::Open => "FileOpen",
            Self::Close => "FileClose",
            Self::Write => "FileWrite",
            Self::Exists => "FileExists",
            Self::Size => "FileSize",
            Self::Read => "FileRead",
            Self::End => "FileEnd",
        }
    }

    pub const fn name(self, language: LanguageMode) -> &'static str {
        match language {
            LanguageMode::French => self.french_name(),
            LanguageMode::English => self.english_name(),
        }
    }
}

/// Resolve one approved advanced operation name.
pub fn operation(name: &str, language: LanguageMode) -> Option<FileOperation> {
    FileOperation::ALL
        .iter()
        .copied()
        .find(|operation| operation.name(language) == name)
}

/// Resource type spelling.
pub const fn type_name(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => "Fichier",
        LanguageMode::English => "File",
    }
}

/// Mode type spelling.
pub const fn mode_type_name(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => "ModeFichier",
        LanguageMode::English => "FileMode",
    }
}

/// Status type spelling.
pub const fn status_type_name(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => "StatutFichier",
        LanguageMode::English => "FileStatus",
    }
}

/// Restricted file modes. Values are part of the compiler/runtime contract but
/// are never constructible from arbitrary integers in E source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileMode {
    Read = 1,
    Write = 2,
    Append = 3,
}

impl FileMode {
    pub const ALL: [FileMode; 3] = [Self::Read, Self::Write, Self::Append];

    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Append => "append",
        }
    }

    pub const fn french_name(self) -> &'static str {
        match self {
            Self::Read => "ModeLecture",
            Self::Write => "ModeEcriture",
            Self::Append => "ModeAjout",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Read => "ReadMode",
            Self::Write => "WriteMode",
            Self::Append => "AppendMode",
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

/// One approved file constant declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileConstant {
    Mode(FileMode),
    Status(FileStatus),
}

/// All approved constants in deterministic declaration order.
pub fn constants(language: LanguageMode) -> Vec<(&'static str, FileConstant)> {
    let mut values = Vec::new();
    for mode in FileMode::ALL {
        values.push((mode.name(language), FileConstant::Mode(mode)));
    }
    for status in FileStatus::ALL {
        values.push((status.name(language), FileConstant::Status(status)));
    }
    values
}

/// Resolve one approved mode constant.
pub fn mode_constant(name: &str, language: LanguageMode) -> Option<FileMode> {
    FileMode::ALL
        .iter()
        .copied()
        .find(|mode| mode.name(language) == name)
}

/// Portable file-operation statuses. Native errno/GetLastError values are
/// mapped to this bounded vocabulary and are not exposed directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileStatus {
    Success = 0,
    InvalidPath = 1,
    NotFound = 2,
    AccessDenied = 3,
    ResourceExhausted = 4,
    IOError = 5,
    CloseError = 6,
    UnsupportedOperation = 7,
    InvalidKind = 8,
    SizeOverflow = 9,
    InvalidEncoding = 10,
    RequestTooSmall = 11,
}

impl FileStatus {
    pub const ALL: [FileStatus; 12] = [
        Self::Success,
        Self::InvalidPath,
        Self::NotFound,
        Self::AccessDenied,
        Self::ResourceExhausted,
        Self::IOError,
        Self::CloseError,
        Self::UnsupportedOperation,
        Self::InvalidKind,
        Self::SizeOverflow,
        Self::InvalidEncoding,
        Self::RequestTooSmall,
    ];

    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::InvalidPath => "invalid-path",
            Self::NotFound => "not-found",
            Self::AccessDenied => "access-denied",
            Self::ResourceExhausted => "resource-exhausted",
            Self::IOError => "io-error",
            Self::CloseError => "close-error",
            Self::UnsupportedOperation => "unsupported-operation",
            Self::InvalidKind => "invalid-kind",
            Self::SizeOverflow => "size-overflow",
            Self::InvalidEncoding => "invalid-encoding",
            Self::RequestTooSmall => "request-too-small",
        }
    }

    pub const fn french_name(self) -> &'static str {
        match self {
            Self::Success => "FichierSucces",
            Self::InvalidPath => "FichierCheminInvalide",
            Self::NotFound => "FichierIntrouvable",
            Self::AccessDenied => "FichierAccesRefuse",
            Self::ResourceExhausted => "FichierRessourcesInsuffisantes",
            Self::IOError => "FichierErreurES",
            Self::CloseError => "FichierErreurFermeture",
            Self::UnsupportedOperation => "FichierOperationNonSupportee",
            Self::InvalidKind => "FichierTypeInvalide",
            Self::SizeOverflow => "FichierTailleDepassee",
            Self::InvalidEncoding => "FichierEncodageInvalide",
            Self::RequestTooSmall => "FichierRequeteTropPetite",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Success => "FileSuccess",
            Self::InvalidPath => "FileInvalidPath",
            Self::NotFound => "FileNotFound",
            Self::AccessDenied => "FileAccessDenied",
            Self::ResourceExhausted => "FileResourceExhausted",
            Self::IOError => "FileIOError",
            Self::CloseError => "FileCloseError",
            Self::UnsupportedOperation => "FileUnsupportedOperation",
            Self::InvalidKind => "FileInvalidKind",
            Self::SizeOverflow => "FileSizeOverflow",
            Self::InvalidEncoding => "FileInvalidEncoding",
            Self::RequestTooSmall => "FileRequestTooSmall",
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

/// Resolve one approved status constant.
pub fn status_constant(name: &str, language: LanguageMode) -> Option<FileStatus> {
    FileStatus::ALL
        .iter()
        .copied()
        .find(|status| status.name(language) == name)
}
