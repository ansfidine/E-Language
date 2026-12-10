//! Source files and position mapping.

/// A UTF-8 source file together with a precomputed line index.
#[derive(Debug, Clone)]
pub struct SourceFile {
    name: String,
    text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    /// Create a source file from a display name (usually the path) and text.
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let mut line_starts = vec![0];
        for (index, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(index + 1);
            }
        }
        Self {
            name: name.into(),
            text,
            line_starts,
        }
    }

    /// Display name used in diagnostics (usually the file path).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The full source text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Byte offsets at which each line starts.
    pub fn line_starts(&self) -> &[usize] {
        &self.line_starts
    }

    /// Number of lines; a trailing newline yields a final empty line.
    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// Convert a byte offset into a 1-based `(line, column)` pair.
    ///
    /// Columns count Unicode scalar values, not bytes, so diagnostics line up
    /// with what an editor shows.
    pub fn line_col(&self, offset: usize) -> (usize, usize) {
        let offset = offset.min(self.text.len());
        let line_index = match self.line_starts.binary_search(&offset) {
            Ok(index) => index,
            Err(index) => index.saturating_sub(1),
        };
        let line_start = self.line_starts[line_index];
        let column = self.text[line_start..offset].chars().count() + 1;
        (line_index + 1, column)
    }

    /// Text of a 1-based line, without the trailing newline or carriage return.
    pub fn line_text(&self, line: usize) -> &str {
        let index = line.saturating_sub(1);
        let Some(&start) = self.line_starts.get(index) else {
            return "";
        };
        let end = self
            .line_starts
            .get(index + 1)
            .copied()
            .unwrap_or(self.text.len());
        let mut text = &self.text[start..end];
        if let Some(stripped) = text.strip_suffix('\n') {
            text = stripped;
        }
        if let Some(stripped) = text.strip_suffix('\r') {
            text = stripped;
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::SourceFile;

    #[test]
    fn line_col_tracks_unicode_columns() {
        let source = SourceFile::new("t.e", "aé\nbc\n");
        assert_eq!(source.line_col(0), (1, 1));
        assert_eq!(source.line_col(1), (1, 2));
        assert_eq!(source.line_col(4), (2, 1));
        assert_eq!(source.line_text(1), "aé");
        assert_eq!(source.line_text(2), "bc");
        assert_eq!(source.line_count(), 3);
    }

    #[test]
    fn line_text_strips_crlf() {
        let source = SourceFile::new("t.e", "one\r\ntwo\r\n");
        assert_eq!(source.line_text(1), "one");
        assert_eq!(source.line_text(2), "two");
        assert_eq!(source.line_text(3), "");
    }

    #[test]
    fn positions_past_the_end_are_clamped() {
        let source = SourceFile::new("t.e", "abc");
        assert_eq!(source.line_col(10), (1, 4));
        assert_eq!(source.line_text(99), "");
    }
}
