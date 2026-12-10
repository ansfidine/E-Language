//! Languages in which diagnostics can be rendered.
//!
//! Diagnostic **codes** are language independent; only message text and notes
//! are localized. The renderer never changes spans, severities or exit codes.

/// Target language for diagnostic messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    French,
    English,
}

impl Locale {
    /// Directive / CLI tag: `"fr"` or `"en"`.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::French => "fr",
            Self::English => "en",
        }
    }

    /// Parse a locale tag from the CLI or configuration.
    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "fr" => Some(Self::French),
            "en" => Some(Self::English),
            _ => None,
        }
    }

    /// Human-readable name, itself localized.
    pub const fn display_name(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::French, Locale::French) => "français",
            (Self::French, Locale::English) => "French",
            (Self::English, Locale::French) => "anglais",
            (Self::English, Locale::English) => "English",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Locale;

    #[test]
    fn tags_round_trip() {
        assert_eq!(Locale::from_tag("fr"), Some(Locale::French));
        assert_eq!(Locale::from_tag("en"), Some(Locale::English));
        assert_eq!(Locale::from_tag("de"), None);
        assert_eq!(Locale::French.tag(), "fr");
        assert_eq!(Locale::English.tag(), "en");
    }

    #[test]
    fn display_names_are_localized() {
        assert_eq!(Locale::French.display_name(Locale::French), "français");
        assert_eq!(Locale::French.display_name(Locale::English), "French");
        assert_eq!(Locale::English.display_name(Locale::French), "anglais");
        assert_eq!(Locale::English.display_name(Locale::English), "English");
    }
}
