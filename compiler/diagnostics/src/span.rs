//! Byte-oriented source spans.

/// A half-open byte range `start..end` into a UTF-8 source file.
///
/// Offsets always fall on UTF-8 character boundaries because they are produced
/// by the lexer, which only advances whole characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    /// Create a new span.
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Create an empty (point) span at `position`.
    pub const fn empty(position: usize) -> Self {
        Self {
            start: position,
            end: position,
        }
    }

    /// Length in bytes. Spans are created with `end >= start`.
    pub const fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Whether the span is empty (a point).
    pub const fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// The smallest span covering both `self` and `other`.
    pub fn merge(self, other: Self) -> Self {
        Self::new(self.start.min(other.start), self.end.max(other.end))
    }
}

#[cfg(test)]
mod tests {
    use super::Span;

    #[test]
    fn merge_covers_both_spans() {
        let merged = Span::new(3, 5).merge(Span::new(8, 12));
        assert_eq!(merged, Span::new(3, 12));
    }

    #[test]
    fn empty_span_is_a_point() {
        let span = Span::empty(7);
        assert!(span.is_empty());
        assert_eq!(span.len(), 0);
        assert_eq!(span.start, 7);
        assert_eq!(span.end, 7);
    }
}
