#![expect(
    missing_docs,
    clippy::expect_used,
    reason = "ported from PoitoMark2; kept close to the original for diffing"
)]
// Ported from PoitoMark2 (same author, GPL-3.0-only). See THIRD_PARTY_NOTICES.md.

//! Source-range helpers for preview interactions.
//!
//! These functions keep the preview's hit targets tied to exact byte ranges in
//! the original Markdown: table cell ranges, task checkbox markers, and find
//! matches. They are deliberately independent of the block parser so the same
//! rules can be unit-tested without a UI.

use std::ops::Range;

/// A table cell's editable content range and its unescaped logical text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableCellSource {
    pub range: Range<usize>,
    pub text: String,
}

/// Returns the source range for one table cell.
///
/// `row == None` addresses the header row; `Some(row)` addresses a body row
/// (zero based, excluding the delimiter row). The returned range excludes the
/// cell's padding whitespace and the column pipes.
pub fn table_cell_source(
    source: &str,
    table: Range<usize>,
    row: Option<usize>,
    column: usize,
) -> Option<TableCellSource> {
    let table_text = source.get(table.clone())?;
    let mut offset = table.start;
    let mut body_row = 0usize;

    for (line_index, raw_line) in table_text.split_inclusive('\n').enumerate() {
        let line = strip_line_ending(raw_line);
        let is_header = line_index == 0;
        let is_delimiter = line_index == 1;
        let matches = if is_header {
            row.is_none()
        } else if is_delimiter {
            false
        } else if row == Some(body_row) {
            true
        } else {
            body_row += 1;
            false
        };
        if matches {
            return cell_in_line(source, offset, line, column);
        }
        offset += raw_line.len();
    }
    None
}

/// Converts stored cell text back to the logical text shown in the editor.
fn unescape_cell_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.peek().copied() {
                Some('\\') => {
                    out.push('\\');
                    chars.next();
                }
                Some('|') => {
                    out.push('|');
                    chars.next();
                }
                _ => out.push('\\'),
            },
            '<' => {
                let rest: String = chars.clone().collect();
                let lower = rest.to_ascii_lowercase();
                if lower.starts_with("br>") {
                    out.push('\n');
                    for _ in 0..3 {
                        chars.next();
                    }
                } else if lower.starts_with("br/>") {
                    out.push('\n');
                    for _ in 0..4 {
                        chars.next();
                    }
                } else if lower.starts_with("br />") {
                    out.push('\n');
                    for _ in 0..5 {
                        chars.next();
                    }
                } else {
                    out.push('<');
                }
            }
            _ => out.push(ch),
        }
    }
    out
}

fn cell_in_line(
    source: &str,
    line_offset: usize,
    line: &str,
    column: usize,
) -> Option<TableCellSource> {
    let segments = cell_segments(line);
    let (start, end) = *segments.get(column)?;
    let raw = line.get(start..end)?;
    let leading = raw.len() - raw.trim_start_matches([' ', '\t']).len();
    let trailing = raw.len() - raw.trim_end_matches([' ', '\t']).len();
    let content_start = start + leading;
    let content_end = end.saturating_sub(trailing).max(content_start);
    let range = line_offset + content_start..line_offset + content_end;
    let text = unescape_cell_text(source.get(range.clone())?);
    Some(TableCellSource { range, text })
}

/// Splits a table line into cell byte ranges, excluding the outer pipes.
fn cell_segments(line: &str) -> Vec<(usize, usize)> {
    let bytes = line.as_bytes();
    let mut pipes = Vec::new();
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'|' && !is_escaped(line, index) {
            pipes.push(index);
        }
    }
    if pipes.is_empty() {
        return vec![(0, line.len())];
    }

    let mut segments = Vec::new();
    let first_is_outer = line[..pipes[0]].trim().is_empty();
    if !first_is_outer {
        segments.push((0, pipes[0]));
    }
    for pair in pipes.windows(2) {
        segments.push((pair[0] + 1, pair[1]));
    }
    let last = *pipes.last().expect("pipes is not empty");
    if !line[last + 1..].trim().is_empty() {
        segments.push((last + 1, line.len()));
    }
    segments
}

fn strip_line_ending(raw: &str) -> &str {
    raw.strip_suffix("\r\n")
        .or_else(|| raw.strip_suffix('\n'))
        .unwrap_or(raw)
}

fn is_escaped(text: &str, index: usize) -> bool {
    let bytes = text.as_bytes();
    let mut backslashes = 0usize;
    let mut cursor = index;
    while cursor > 0 && bytes[cursor - 1] == b'\\' {
        backslashes += 1;
        cursor -= 1;
    }
    backslashes % 2 == 1
}

/// A task checkbox marker (`[ ]`, `[x]`, `[X]`) in source order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskMarker {
    pub range: Range<usize>,
    pub checked: bool,
}

/// Scans list task items and table-cell task markers in document order.
///
/// Fenced code blocks are skipped, and table cells skip link-shaped
/// `[x](url)` markers, matching the current application's task-index rule.
pub fn task_markers(source: &str) -> Vec<TaskMarker> {
    let lines: Vec<(usize, &str)> = source
        .split_inclusive('\n')
        .scan(0usize, |offset, raw| {
            let start = *offset;
            *offset += raw.len();
            Some((start, strip_line_ending(raw)))
        })
        .collect();

    let mut table_lines = vec![false; lines.len()];
    for index in 0..lines.len().saturating_sub(1) {
        if lines[index].1.contains('|') && is_table_delimiter_line(lines[index + 1].1) {
            table_lines[index] = true;
            table_lines[index + 1] = true;
            let mut body = index + 2;
            while body < lines.len() && lines[body].1.contains('|') {
                table_lines[body] = true;
                body += 1;
            }
        }
    }

    let mut markers = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    for (line_index, (line_start, line)) in lines.iter().copied().enumerate() {
        let trimmed = line.trim_start_matches([' ', '\t']);
        if let Some((marker, count)) = fence_marker(trimmed) {
            match fence {
                Some((open_marker, open_count)) if marker == open_marker && count >= open_count => {
                    fence = None;
                }
                None => fence = Some((marker, count)),
                _ => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }

        if table_lines[line_index] {
            if is_table_delimiter_line(line) {
                continue;
            }
            for (start, end) in cell_segments(line) {
                cell_task_markers(line, line_start, start, end, &mut markers);
            }
            continue;
        }

        if let Some((checked, marker_offset, len)) = list_task_marker(line) {
            let marker_start = line_start + marker_offset;
            markers.push(TaskMarker {
                range: marker_start..marker_start + len,
                checked,
            });
        }
    }
    markers
}

fn fence_marker(trimmed: &str) -> Option<(u8, usize)> {
    let bytes = trimmed.as_bytes();
    let marker = *bytes.first()?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let count = bytes.iter().take_while(|byte| **byte == marker).count();
    (count >= 3).then_some((marker, count))
}

fn is_task_space(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\u{00A0}' | '\u{3000}' | '\u{FEFF}')
}

fn skip_task_spaces(text: &str, mut cursor: usize) -> usize {
    for ch in text[cursor..].chars() {
        if is_task_space(ch) {
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }
    cursor
}

fn list_task_marker(line: &str) -> Option<(bool, usize, usize)> {
    let mut cursor = skip_task_spaces(line, 0);
    let bytes = line.as_bytes();
    match bytes.get(cursor).copied() {
        Some(b'-' | b'+' | b'*') => cursor += 1,
        Some(b'0'..=b'9') => {
            while matches!(bytes.get(cursor), Some(b'0'..=b'9')) {
                cursor += 1;
            }
            if bytes.get(cursor) != Some(&b'.') {
                return None;
            }
            cursor += 1;
        }
        _ => return None,
    }
    let whitespace_start = cursor;
    cursor = skip_task_spaces(line, cursor);
    if cursor == whitespace_start {
        return None;
    }
    let (checked, len) = task_marker_prefix(line.get(cursor..)?)?;
    Some((checked, cursor, len))
}

fn task_marker_prefix(text: &str) -> Option<(bool, usize)> {
    let mut chars = text.chars();
    if chars.next()? != '[' {
        return None;
    }
    let marker = chars.next()?;
    let checked = match marker {
        'x' | 'X' => true,
        ch if is_task_space(ch) => false,
        _ => return None,
    };
    if chars.next()? != ']' {
        return None;
    }
    Some((checked, '['.len_utf8() + marker.len_utf8() + ']'.len_utf8()))
}

fn cell_task_markers(
    line: &str,
    line_start: usize,
    start: usize,
    end: usize,
    out: &mut Vec<TaskMarker>,
) {
    let Some(cell) = line.get(start..end) else {
        return;
    };
    if cell.len() < 3 {
        return;
    }
    let mut in_code = vec![false; cell.len()];
    mark_inline_code(cell, &mut in_code);
    let bytes = cell.as_bytes();
    let mut index = 0usize;
    while index < cell.len() {
        if bytes[index] != b'[' {
            index += 1;
            continue;
        }
        let Some((checked, len)) = task_marker_prefix(&cell[index..]) else {
            index += 1;
            continue;
        };
        if in_code[index..index + len].iter().any(|marked| *marked) {
            index += 1;
            continue;
        }
        let after = index + len;
        if !is_escaped_in_cell(cell, index) && bytes.get(after) == Some(&b'(') {
            index = after;
            continue;
        }
        let marker_start = line_start + start + index;
        out.push(TaskMarker {
            range: marker_start..marker_start + len,
            checked,
        });
        index = after;
    }
}

fn is_escaped_in_cell(cell: &str, index: usize) -> bool {
    let bytes = cell.as_bytes();
    let mut backslashes = 0usize;
    let mut cursor = index;
    while cursor > 0 && bytes[cursor - 1] == b'\\' {
        backslashes += 1;
        cursor -= 1;
    }
    backslashes % 2 == 1
}

fn mark_inline_code(cell: &str, in_code: &mut [bool]) {
    let bytes = cell.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] != b'`' {
            index += 1;
            continue;
        }
        let mut ticks = 0usize;
        while index + ticks < bytes.len() && bytes[index + ticks] == b'`' {
            ticks += 1;
        }
        if let Some(close) = find_backtick_run(cell, index + ticks, ticks) {
            for slot in &mut in_code[index + ticks..close] {
                *slot = true;
            }
            index = close + ticks;
        } else {
            index += ticks;
        }
    }
}

fn find_backtick_run(text: &str, from: usize, ticks: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut index = from;
    while index < bytes.len() {
        if bytes[index] != b'`' {
            index += 1;
            continue;
        }
        let mut run = 0usize;
        while index + run < bytes.len() && bytes[index + run] == b'`' {
            run += 1;
        }
        if run == ticks {
            return Some(index);
        }
        index += run;
    }
    None
}

fn is_table_delimiter_line(line: &str) -> bool {
    if !line.contains('|') {
        return false;
    }
    let segments = cell_segments(line);
    !segments.is_empty()
        && segments.iter().all(|(start, end)| {
            let cell = line[*start..*end].trim();
            let cell = cell.strip_prefix(':').unwrap_or(cell);
            let cell = cell.strip_suffix(':').unwrap_or(cell);
            !cell.is_empty() && cell.bytes().all(|byte| byte == b'-')
        })
}

/// Finds non-overlapping matches in source or display text.
pub fn find_matches(text: &str, query: &str, case_sensitive: bool) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        return text
            .match_indices(query)
            .map(|(start, found)| start..start + found.len())
            .collect();
    }

    let mut folded = String::with_capacity(text.len());
    let mut char_map = Vec::with_capacity(text.len());
    for (index, ch) in text.char_indices() {
        let end = index + ch.len_utf8();
        for lowered in ch.to_lowercase() {
            folded.push(lowered);
            for _ in 0..lowered.len_utf8() {
                char_map.push((index, end));
            }
        }
    }
    let needle = query.to_lowercase();
    let mut matches = Vec::new();
    let mut start = 0usize;
    while let Some(found) = folded[start..].find(&needle) {
        let found_start = start + found;
        let found_end = found_start + needle.len();
        let original_start = char_map[found_start].0;
        let original_end = char_map[found_end - 1].1;
        matches.push(original_start..original_end);
        start = found_end;
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_cell_ranges_exclude_pipes_and_padding() {
        let source = "| Name | Note |\n| --- | --- |\n| A | hello |\n";
        let header = table_cell_source(source, 0..source.len(), None, 1).expect("header");
        assert_eq!(header.text, "Note");
        assert_eq!(&source[header.range], "Note");

        let body = table_cell_source(source, 0..source.len(), Some(0), 0).expect("body");
        assert_eq!(body.text, "A");
        assert_eq!(&source[body.range], "A");

        assert!(table_cell_source(source, 0..source.len(), Some(1), 0).is_none());
    }

    #[test]
    fn table_cell_handles_escaped_pipes() {
        let source = "| A | B |\n| --- | --- |\n| a \\| b | c |\n";
        let cell = table_cell_source(source, 0..source.len(), Some(0), 0).expect("cell");
        assert_eq!(cell.text, "a | b");
        assert_eq!(&source[cell.range], "a \\| b");
    }

    #[test]
    fn task_markers_follow_document_order_and_skip_code() {
        let source = "- [ ] first\n- [x] second\n\n```\n- [ ] code\n```\n\n| A | B |\n| --- | --- |\n| [ ] cell | [x](https://example.com) |\n";
        let markers = task_markers(source);
        assert_eq!(markers.len(), 3, "{markers:?}");
        assert!(!markers[0].checked);
        assert!(markers[1].checked);
        assert!(!markers[2].checked);
        assert_eq!(&source[markers[2].range.clone()], "[ ]");
    }

    #[test]
    fn table_cell_markers_skip_inline_code_and_links_but_keep_escaped_brackets() {
        let code = "| 状態 |\n| --- |\n| `[ ]` [x] |\n";
        let markers = task_markers(code);
        assert_eq!(markers.len(), 1, "{markers:?}");
        assert!(markers[0].checked);
        assert_eq!(&code[markers[0].range.clone()], "[x]");

        let multiple = "| 状態 |\n| --- |\n| [ ] と [x] |\n";
        assert_eq!(task_markers(multiple).len(), 2);

        let escaped = "| 状態 |\n| --- |\n| \\[ ] |\n";
        let markers = task_markers(escaped);
        assert_eq!(markers.len(), 1, "{markers:?}");
        assert_eq!(&escaped[markers[0].range.clone()], "[ ]");

        let link = "| 状態 |\n| --- |\n| [x](https://example.com) |\n";
        assert!(task_markers(link).is_empty());
    }

    #[test]
    fn list_task_markers_require_the_inventory_marker_syntax() {
        assert_eq!(
            task_markers("1. [ ] one\n* [ ] two\n+ [x] three\n").len(),
            3
        );
        assert!(task_markers("1) [ ] not a task\n").is_empty());
        assert_eq!(task_markers("\u{00a0}- [ ] indented\n").len(), 1);
    }

    #[test]
    fn find_matches_is_non_overlapping_and_case_aware() {
        assert_eq!(find_matches("aaaa", "aa", true), vec![0..2, 2..4]);
        assert!(find_matches("abc", "", true).is_empty());
        assert_eq!(
            find_matches("Hello hello", "hello", false),
            vec![0..5, 6..11]
        );
        assert_eq!(
            find_matches("Hello", "hello", true),
            Vec::<Range<usize>>::new()
        );
        assert_eq!(find_matches("Äpfel äpfel", "ä", false), vec![0..2, 7..9]);
    }
}
