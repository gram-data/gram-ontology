//! Lowering a file with gram-frame, and turning the frame's diagnostics into this command's
//! diagnostics (ADR-001 §2.2, steps 1 and 3).

use std::ops::Range as ByteRange;

use gram_diagnostics::{Diagnostic, Position, Range, Severity};
use gram_frame::{Lowering, Severity as FrameSeverity};

/// Lower `source`: the frame, its provenance and the universal diagnostics.
pub fn lower_file(source: &str) -> Lowering {
    gram_frame::lower(source)
}

/// Converts byte offsets into 0-based line and UTF-16 character positions, which is what
/// `gram-diagnostics` ranges hold.
pub struct LineIndex<'a> {
    source: &'a str,
    starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut starts = vec![0];
        starts.extend(source.match_indices('\n').map(|(i, _)| i + 1));
        LineIndex { source, starts }
    }

    pub fn position(&self, offset: usize) -> Position {
        let offset = offset.min(self.source.len());
        let line = self.starts.partition_point(|&s| s <= offset) - 1;
        let start = self.starts[line];
        // Offsets from the frame are on character boundaries; guard anyway.
        let mut end = offset;
        while !self.source.is_char_boundary(end) {
            end -= 1;
        }
        let character = self.source[start..end].encode_utf16().count();
        Position {
            line: line as u32,
            character: character as u32,
        }
    }

    /// The byte offset of a position (the inverse of [`position`](Self::position)); a position
    /// past the end of its line or file is clamped.
    pub fn offset(&self, position: &Position) -> usize {
        let line = (position.line as usize).min(self.starts.len() - 1);
        let start = self.starts[line];
        let end = self
            .starts
            .get(line + 1)
            .copied()
            .unwrap_or(self.source.len());
        let mut units = 0u32;
        for (i, c) in self.source[start..end].char_indices() {
            if units >= position.character {
                return start + i;
            }
            units += c.len_utf16() as u32;
        }
        end
    }

    pub fn range(&self, span: &ByteRange<usize>) -> Range {
        Range {
            start: self.position(span.start),
            end: self.position(span.end),
        }
    }
}

/// One frame diagnostic as this command's diagnostic: the frame's code, severity, message and
/// help, at the diagnostic's span.
pub fn frame_diagnostic(d: &gram_frame::Diagnostic, index: &LineIndex) -> Diagnostic {
    Diagnostic {
        severity: match d.severity {
            FrameSeverity::Error => Severity::Error,
            FrameSeverity::Warning => Severity::Warning,
        },
        rule: d.code.as_str().into(),
        message: d.message.clone(),
        range: index.range(&d.span),
        code: None,
        help: Some(d.help.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(source: &str, offset: usize) -> (u32, u32) {
        let p = LineIndex::new(source).position(offset);
        (p.line, p.character)
    }

    #[test]
    fn positions_count_utf16_after_non_ascii() {
        // "é" is 2 bytes and 1 UTF-16 unit; "😀" is 4 bytes and 2 units.
        let s = "(é😀a)";
        assert_eq!(pos(s, s.find('a').unwrap()), (0, 4));
    }

    #[test]
    fn a_span_at_the_end_of_the_file() {
        let s = "(a)\n(b)";
        assert_eq!(pos(s, s.len()), (1, 3));
        assert_eq!(pos(s, 99), (1, 3));
    }

    #[test]
    fn crlf_lines_start_after_the_line_feed() {
        let s = "(a)\r\n(b)";
        assert_eq!(pos(s, s.find("(b").unwrap()), (1, 0));
    }

    #[test]
    fn offset_inverts_position() {
        let s = "(é😀a)\n(b)";
        let index = LineIndex::new(s);
        for (i, _) in s.char_indices() {
            assert_eq!(index.offset(&index.position(i)), i, "at {i}");
        }
    }

    #[test]
    fn a_range_spans_lines() {
        let s = "[a |\n b]";
        let r = LineIndex::new(s).range(&(0..s.len()));
        assert_eq!((r.start.line, r.end.line, r.end.character), (0, 1, 3));
    }
}
