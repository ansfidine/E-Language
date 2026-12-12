//! Structured diagnostics and plain-text rendering.

use crate::source::SourceFile;
use crate::span::Span;

/// Severity of a compiler diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

impl Severity {
    /// Lower-case label used in rendered output.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Note => "note",
        }
    }
}

/// A single structured compiler diagnostic.
///
/// Codes are stable and follow the namespace documented in
/// `docs/architecture/COMPILER_ARCHITECTURE.md` (for example `E-L0001` for
/// lexical errors). Codes must not be renumbered casually: users and tests
/// depend on them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
    pub span: Option<Span>,
    /// Module/source index for project-wide diagnostics (`None` = primary).
    pub source: Option<usize>,
    pub notes: Vec<String>,
}

impl Diagnostic {
    /// Create an error diagnostic.
    pub fn error(
        code: &'static str,
        message: impl Into<String>,
        span: impl Into<Option<Span>>,
    ) -> Self {
        Self {
            severity: Severity::Error,
            code,
            message: message.into(),
            span: span.into(),
            source: None,
            notes: Vec::new(),
        }
    }

    /// Create a warning diagnostic.
    pub fn warning(
        code: &'static str,
        message: impl Into<String>,
        span: impl Into<Option<Span>>,
    ) -> Self {
        Self {
            severity: Severity::Warning,
            code,
            message: message.into(),
            span: span.into(),
            source: None,
            notes: Vec::new(),
        }
    }

    /// Attach a project source index.
    pub fn with_source(mut self, source: usize) -> Self {
        self.source = Some(source);
        self
    }

    /// Attach an explanatory note.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    /// Lower-case severity label.
    pub fn label(&self) -> &'static str {
        self.severity.label()
    }
}

/// A collection of diagnostics produced by a compiler stage.
#[derive(Debug, Clone, Default)]
pub struct Diagnostics {
    items: Vec<Diagnostic>,
}

/// Upper bound on retained diagnostics per compiler stage. This prevents a
/// malformed source from producing unbounded output or memory growth.
const MAX_DIAGNOSTICS: usize = 200;

impl Diagnostics {
    /// Create an empty collection.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append one diagnostic.
    pub fn push(&mut self, diagnostic: Diagnostic) {
        if self.items.len() < MAX_DIAGNOSTICS {
            self.items.push(diagnostic);
        }
    }

    /// Convenience constructor for errors.
    pub fn error(
        &mut self,
        code: &'static str,
        message: impl Into<String>,
        span: impl Into<Option<Span>>,
    ) {
        self.push(Diagnostic::error(code, message, span));
    }

    /// Convenience constructor for warnings.
    pub fn warning(
        &mut self,
        code: &'static str,
        message: impl Into<String>,
        span: impl Into<Option<Span>>,
    ) {
        self.push(Diagnostic::warning(code, message, span));
    }

    /// Move all diagnostics from `other` into `self`.
    pub fn extend(&mut self, other: Self) {
        self.items.extend(other.items);
    }

    /// Drop diagnostics after `len`, keeping the first `len` entries.
    ///
    /// Used to discard speculative diagnostics emitted during a contextual
    /// literal-typing retry that did not succeed.
    pub fn truncate(&mut self, len: usize) {
        self.items.truncate(len);
    }

    /// Iterate over the diagnostics in emission order.
    pub fn iter(&self) -> std::slice::Iter<'_, Diagnostic> {
        self.items.iter()
    }

    /// Borrow the diagnostics as a slice.
    pub fn as_slice(&self) -> &[Diagnostic] {
        &self.items
    }

    /// Number of diagnostics.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether no diagnostics were emitted.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Whether at least one error was emitted.
    pub fn has_errors(&self) -> bool {
        self.items
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    }

    /// Number of error-severity diagnostics.
    pub fn error_count(&self) -> usize {
        self.items
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Error)
            .count()
    }
}

/// Render a diagnostic as plain text:
///
/// ```text
/// error[E-L0100]: unexpected character `?`
///  --> main.e:2:9
///   |
/// 2 | definir ? x;
///   |         ^
/// ```
pub fn render(source: &SourceFile, diagnostic: &Diagnostic) -> String {
    let mut out = String::new();
    out.push_str(diagnostic.label());
    out.push('[');
    out.push_str(diagnostic.code);
    out.push_str("]: ");
    out.push_str(&diagnostic.message);
    out.push('\n');

    if let Some(span) = diagnostic.span {
        let (line, column) = source.line_col(span.start);
        out.push_str(&format!(" --> {}:{line}:{column}\n", source.name()));

        let line_text = source.line_text(line);
        let characters: Vec<char> = line_text.chars().collect();
        const MAX_RENDERED_CHARS: usize = 240;
        let mut start = 0usize;
        let mut end = characters.len();
        if characters.len() > MAX_RENDERED_CHARS {
            let column_zero = column.saturating_sub(1);
            start = column_zero.saturating_sub(MAX_RENDERED_CHARS / 2);
            end = (start + MAX_RENDERED_CHARS).min(characters.len());
            start = end.saturating_sub(MAX_RENDERED_CHARS);
        }
        let prefix = start > 0;
        let suffix = end < characters.len();
        let gutter = line.to_string().len();
        let padding = " ".repeat(gutter);

        out.push_str(&format!("{padding} |\n"));
        out.push_str(&format!("{line} | "));
        if prefix {
            out.push('…');
        }
        for character in &characters[start..end] {
            out.push(if *character == '\t' { ' ' } else { *character });
        }
        if suffix {
            out.push('…');
        }
        out.push('\n');
        let prefix_width = usize::from(prefix);
        let rendered_len = prefix_width + (end - start) + usize::from(suffix);
        let caret_column = column
            .saturating_sub(1)
            .saturating_sub(start)
            .saturating_add(prefix_width);
        out.push_str(&format!("{padding} | "));
        out.push_str(&" ".repeat(caret_column));

        let width = if span.end > span.start {
            let (end_line, end_column) = source.line_col(span.end);
            if end_line == line {
                end_column.saturating_sub(column)
            } else {
                line_text.chars().count() + 1 - column
            }
        } else {
            0
        };
        let width = width.min(rendered_len.saturating_sub(caret_column)).max(1);
        out.push_str(&"^".repeat(width));
        out.push('\n');
    }

    for note in &diagnostic.notes {
        out.push_str("  = note: ");
        out.push_str(note);
        out.push('\n');
    }

    out
}

#[cfg(test)]
mod tests {
    use super::{render, Diagnostic, Diagnostics};
    use crate::source::SourceFile;
    use crate::span::Span;

    #[test]
    fn renders_error_with_caret() {
        let source = SourceFile::new("test.e", "@lang fr;\ndefinir ? x;\n");
        let diagnostic =
            Diagnostic::error("E-L0100", "unexpected character `?`", Span::new(18, 19));
        let rendered = render(&source, &diagnostic);
        assert!(rendered.contains("error[E-L0100]: unexpected character `?`"));
        assert!(rendered.contains("test.e:2:9"));
        assert!(rendered.contains("2 | definir ? x;"));
        assert!(rendered.contains('^'));
    }

    #[test]
    fn renders_notes_and_empty_spans() {
        let source = SourceFile::new("t.e", "abc");
        let diagnostic = Diagnostic::error("E-L0001", "msg", Span::empty(0)).with_note("a hint");
        let rendered = render(&source, &diagnostic);
        assert!(rendered.contains("= note: a hint"));
        assert!(rendered.contains('^'));
    }

    #[test]
    fn long_source_lines_are_truncated_without_losing_the_caret() {
        let text = format!("{}?{}", "a".repeat(1000), "b".repeat(1000));
        let source = SourceFile::new("long.e", &text);
        let diagnostic = Diagnostic::error("E-L0100", "bad", Span::new(1000, 1001));
        let rendered = render(&source, &diagnostic);
        assert!(rendered.contains('…'));
        assert!(rendered.contains('^'));
        assert!(rendered.len() < 2000, "rendered {} bytes", rendered.len());
    }

    #[test]
    fn diagnostics_are_capped_to_prevent_floods() {
        let mut diagnostics = Diagnostics::new();
        for index in 0..1000 {
            diagnostics.error("E-L0001", format!("error {index}"), Span::empty(0));
        }
        assert_eq!(diagnostics.len(), 200);
    }

    #[test]
    fn diagnostics_track_error_severity() {
        let mut diagnostics = Diagnostics::new();
        assert!(diagnostics.is_empty());
        diagnostics.warning("E-L9000", "careful", None);
        assert!(!diagnostics.has_errors());
        assert_eq!(diagnostics.error_count(), 0);
        diagnostics.error("E-L8000", "broken", Span::empty(1));
        assert!(diagnostics.has_errors());
        assert_eq!(diagnostics.len(), 2);
        assert_eq!(diagnostics.error_count(), 1);
        assert!(!diagnostics.is_empty());
    }
}
