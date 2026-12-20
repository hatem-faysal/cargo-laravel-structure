//! Small text edits on Rust source, so formatting and comments stay untouched.

use proc_macro2::LineColumn;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// Turns the line and column positions from `proc-macro2` into byte offsets.
pub struct LineIndex<'a> {
    source: &'a str,
    line_starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut line_starts = vec![0];
        line_starts.extend(source.match_indices('\n').map(|(i, _)| i + 1));
        Self { source, line_starts }
    }

    pub fn offset(&self, position: LineColumn) -> usize {
        let line_start = self.line_start(position);
        let line = &self.source[line_start..];
        // Columns count characters, not bytes.
        line.char_indices()
            .nth(position.column)
            .map_or(self.source.len(), |(i, _)| line_start + i)
    }

    pub fn line_start(&self, position: LineColumn) -> usize {
        self.line_starts
            .get(position.line.saturating_sub(1))
            .copied()
            .unwrap_or(self.source.len())
    }
}

/// Applies non-overlapping edits.
pub fn apply(source: &str, mut edits: Vec<Edit>) -> String {
    edits.sort_by_key(|edit| std::cmp::Reverse((edit.start, edit.end)));
    let mut out = source.to_owned();
    for edit in edits {
        out.replace_range(edit.start..edit.end, &edit.text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_edits_from_the_end() {
        let edits = vec![
            Edit {
                start: 0,
                end: 3,
                text: "pub".into(),
            },
            Edit {
                start: 8,
                end: 16,
                text: "controllers".into(),
            },
        ];
        assert_eq!(apply("mod mod handlers;", edits), "pub mod controllers;");
    }

    #[test]
    fn counts_columns_in_characters() {
        let source = "// é\nmod x;";
        let index = LineIndex::new(source);
        assert_eq!(index.offset(LineColumn { line: 1, column: 4 }), 5);
        assert_eq!(index.offset(LineColumn { line: 2, column: 4 }), 10);
    }
}
