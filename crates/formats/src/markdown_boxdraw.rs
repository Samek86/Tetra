// Ported from PoitoMark2 (same author, GPL-3.0-only). See THIRD_PARTY_NOTICES.md.

//! Box-drawing tables and diagrams.
//!
//! The original renderer rewrites the source before Markdown parsing. This
//! post-pass finds the same regions in the original source and splices a
//! table or a `box-drawing-diagram` code block over them, so inline-edit and
//! scroll-sync ranges still point at the bytes the user typed.

use std::ops::Range;

use super::{Block, BlockKind, CellAlign, InlineSpan, InlineStyle};

#[derive(Clone, Debug)]
struct Replacement {
    source: Range<usize>,
    kind: BlockKind,
}

/// True when a later [`apply_box_drawing`] pass can change the block list.
/// Plain Markdown returns false without scanning for table shapes.
pub fn box_drawing_may_apply(source: &str, convert_tables: bool, preserve_diagrams: bool) -> bool {
    (convert_tables || preserve_diagrams) && contains_structure(source)
}

/// Applies the box-drawing settings to an already parsed block list.
pub fn apply_box_drawing(
    source: &str,
    blocks: Vec<Block>,
    convert_tables: bool,
    preserve_diagrams: bool,
) -> Vec<Block> {
    if !box_drawing_may_apply(source, convert_tables, preserve_diagrams) {
        return blocks;
    }
    let replacements = find_replacements(source, convert_tables, preserve_diagrams);
    if replacements.is_empty() {
        return blocks;
    }
    splice(blocks, replacements)
}

fn splice(blocks: Vec<Block>, replacements: Vec<Replacement>) -> Vec<Block> {
    let mut out = Vec::with_capacity(blocks.len());
    let mut used = vec![false; replacements.len()];
    for block in blocks {
        if let Some(index) = replacements
            .iter()
            .position(|replacement| ranges_overlap(&block.source, &replacement.source))
        {
            if !used[index] {
                used[index] = true;
                out.push(Block {
                    kind: replacements[index].kind.clone(),
                    source: replacements[index].source.clone(),
                });
            }
            continue;
        }
        out.push(block);
    }
    out
}

fn ranges_overlap(left: &Range<usize>, right: &Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}

struct Line<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

fn simple_lines(source: &str) -> Vec<Line<'_>> {
    let mut lines = Vec::new();
    let mut start = 0;
    for (offset, ch) in source.char_indices() {
        if ch == '\n' {
            let mut end = offset;
            let mut text = &source[start..end];
            if let Some(stripped) = text.strip_suffix('\r') {
                text = stripped;
                end -= 1;
            }
            lines.push(Line { start, end, text });
            start = offset + 1;
        }
    }
    if start <= source.len() {
        let mut end = source.len();
        let mut text = &source[start..];
        if let Some(stripped) = text.strip_suffix('\r') {
            text = stripped;
            end -= 1;
        }
        if start < source.len() || lines.is_empty() {
            lines.push(Line { start, end, text });
        }
    }
    lines
}

fn find_replacements(
    source: &str,
    convert_tables: bool,
    preserve_diagrams: bool,
) -> Vec<Replacement> {
    let lines = simple_lines(source);
    let mut replacements = Vec::new();
    let mut covered = Vec::new();
    let mut in_fence = false;
    let mut fence_char = '\0';
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index].text;
        if in_fence {
            if is_fence_close(line, fence_char) {
                in_fence = false;
                fence_char = '\0';
            }
            index += 1;
            continue;
        }
        if let Some(ch) = fence_open(line) {
            in_fence = true;
            fence_char = ch;
            index += 1;
            continue;
        }
        if let Some(end) = try_parse_box_table(&lines, index) {
            let range = lines[index].start..line_end(&lines[end]);
            covered.push(range.clone());
            if convert_tables && let Some(kind) = table_kind(&lines[index..=end]) {
                replacements.push(Replacement {
                    source: range,
                    kind,
                });
            }
            index = end + 1;
            continue;
        }
        if preserve_diagrams && contains_structure(line) {
            let mut end = index;
            while end + 1 < lines.len() && contains_structure(lines[end + 1].text) {
                end += 1;
            }
            let range = lines[index].start..line_end(&lines[end]);
            let overlaps_table = covered
                .iter()
                .any(|covered| ranges_overlap(covered, &range));
            if !overlaps_table && is_likely_diagram(&lines[index..=end]) {
                let text = lines[index..=end]
                    .iter()
                    .map(|line| line.text)
                    .collect::<Vec<_>>()
                    .join("\n");
                replacements.push(Replacement {
                    source: range,
                    kind: BlockKind::Code {
                        language: Some("box-drawing-diagram".to_owned()),
                        text,
                    },
                });
            }
            index = end + 1;
            continue;
        }
        index += 1;
    }
    replacements
}

fn line_end(line: &Line<'_>) -> usize {
    line.end
}

fn table_kind(lines: &[Line<'_>]) -> Option<BlockKind> {
    let column_count = box_border(lines.first()?.text, '┌', '┬', '┐')?;
    let header = box_row(lines.get(1)?.text, column_count)?;
    let mut rows = Vec::new();
    let mut index = 3;
    while index < lines.len() {
        if box_border(lines[index].text, '└', '┴', '┘') == Some(column_count) {
            break;
        }
        rows.push(box_row(lines[index].text, column_count)?);
        index += 1;
        if index < lines.len() && box_border(lines[index].text, '├', '┼', '┤') == Some(column_count)
        {
            index += 1;
        }
    }
    if rows.is_empty() {
        return None;
    }
    Some(BlockKind::Table {
        headers: header.into_iter().map(plain_cell).collect(),
        alignments: vec![CellAlign::Left; column_count],
        rows: rows
            .into_iter()
            .map(|row| row.into_iter().map(plain_cell).collect())
            .collect(),
    })
}

fn plain_cell(text: String) -> Vec<InlineSpan> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![InlineSpan {
            text,
            style: InlineStyle::default(),
        }]
    }
}

fn try_parse_box_table(lines: &[Line<'_>], start: usize) -> Option<usize> {
    let column_count =
        box_border(lines.get(start)?.text, '┌', '┬', '┐').filter(|count| *count >= 2)?;
    let mut index = start + 1;
    box_row(lines.get(index)?.text, column_count)?;
    index += 1;
    if box_border(lines.get(index)?.text, '├', '┼', '┤') != Some(column_count) {
        return None;
    }
    index += 1;
    let mut rows = 0usize;
    while index < lines.len() {
        if let Some(count) = box_border(lines[index].text, '└', '┴', '┘') {
            if count != column_count || rows == 0 {
                return None;
            }
            return Some(index);
        }
        box_row(lines[index].text, column_count)?;
        rows += 1;
        index += 1;
        if index >= lines.len() {
            return None;
        }
        if let Some(count) = box_border(lines[index].text, '├', '┼', '┤') {
            if count != column_count {
                return None;
            }
            index += 1;
        }
    }
    None
}

fn box_border(line: &str, left: char, separator: char, right: char) -> Option<usize> {
    let value = box_line(line)?;
    let mut chars = value.chars();
    if chars.next() != Some(left) || !value.ends_with(right) || value.chars().count() < 5 {
        return None;
    }
    let inner: String = value.chars().skip(1).collect();
    let inner = inner.strip_suffix(right)?;
    let mut separators = 0usize;
    let mut segment = 0usize;
    for ch in inner.chars() {
        if ch == '─' {
            segment += 1;
            continue;
        }
        if ch != separator || segment == 0 {
            return None;
        }
        separators += 1;
        segment = 0;
    }
    if segment == 0 || separators == 0 {
        return None;
    }
    Some(separators + 1)
}

fn box_row(line: &str, column_count: usize) -> Option<Vec<String>> {
    let value = box_line(line)?;
    if !value.starts_with('│') || !value.ends_with('│') || value.chars().count() < 3 {
        return None;
    }
    let inner: String = value.chars().skip(1).collect();
    let inner = inner.strip_suffix('│')?;
    let cells: Vec<String> = inner
        .split('│')
        .map(|cell| cell.trim().to_owned())
        .collect();
    if cells.len() == column_count {
        Some(cells)
    } else {
        None
    }
}

fn box_line(line: &str) -> Option<&str> {
    let mut indent = 0usize;
    for ch in line.chars() {
        if ch == ' ' {
            indent += 1;
        } else {
            break;
        }
    }
    if indent > 3 || line.chars().nth(indent) == Some('\t') {
        return None;
    }
    let value = line[indent..].trim_end_matches([' ', '\t']);
    if value.is_empty() { None } else { Some(value) }
}

fn fence_open(line: &str) -> Option<char> {
    let rest = line.trim_start_matches([' ', '\t']);
    let ch = rest.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let count = rest.chars().take_while(|item| *item == ch).count();
    (count >= 3).then_some(ch)
}

fn is_fence_close(line: &str, fence: char) -> bool {
    let rest = line.trim_start_matches([' ', '\t']);
    let count = rest.chars().take_while(|item| *item == fence).count();
    count >= 3
        && rest[fence.len_utf8() * count..]
            .chars()
            .all(|ch| ch == ' ' || ch == '\t')
}

fn is_likely_diagram(lines: &[Line<'_>]) -> bool {
    if lines.len() < 3 {
        return false;
    }
    let mut corners = 0;
    let mut horizontal = 0;
    let mut vertical = 0;
    let mut structural = 0;
    for line in lines {
        for ch in line.text.chars() {
            if !is_structure_char(ch) {
                continue;
            }
            structural += 1;
            match ch {
                '┌' | '┐' | '└' | '┘' => corners += 1,
                '─' => horizontal += 1,
                '│' => vertical += 1,
                _ => {}
            }
        }
    }
    corners >= 4 && horizontal >= 4 && vertical >= 2 && structural >= 12
}

fn contains_structure(text: &str) -> bool {
    text.chars().any(is_structure_char)
}

/// True when `text` contains a Box Drawing character (U+2500–U+257F).
///
/// A fenced code block that draws a frame must keep each source line intact.
/// Arrows alone do not count, so a `→` in ordinary code still wraps.
pub fn contains_box_drawing(text: &str) -> bool {
    text.chars()
        .any(|ch| ('\u{2500}'..='\u{257F}').contains(&ch))
}

fn is_structure_char(ch: char) -> bool {
    matches!(
        ch,
        '┌' | '┐'
            | '└'
            | '┘'
            | '├'
            | '┤'
            | '┬'
            | '┴'
            | '┼'
            | '│'
            | '─'
            | '►'
            | '◄'
            | '▲'
            | '▼'
            | '→'
            | '←'
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::parse_blocks;

    #[test]
    fn plain_markdown_skips_the_box_drawing_pass() {
        assert!(!box_drawing_may_apply("# title\n", true, true));
        assert!(!box_drawing_may_apply("┌", false, false));
        assert!(box_drawing_may_apply("┌", true, false));
        assert!(contains_box_drawing("│ x │"));
        assert!(!contains_box_drawing("a → b"));
    }

    #[test]
    fn box_table_becomes_a_markdown_table_over_the_original_range() {
        let source = "┌───┬───┐\n│ A │ B │\n├───┼───┤\n│ 1 │ 2 │\n└───┴───┘\n";
        let blocks = apply_box_drawing(source, parse_blocks(source), true, true);
        assert_eq!(blocks.len(), 1);
        match &blocks[0].kind {
            BlockKind::Table { headers, rows, .. } => {
                assert_eq!(InlineSpan::plain_text(&headers[0]), "A");
                assert_eq!(InlineSpan::plain_text(&headers[1]), "B");
                assert_eq!(headers.len(), 2);
                assert_eq!(InlineSpan::plain_text(&rows[0][0]), "1");
                assert_eq!(InlineSpan::plain_text(&rows[0][1]), "2");
            }
            other => panic!("expected table, got {other:?}"),
        }
        assert_eq!(blocks[0].source.start, 0);
        assert!(blocks[0].source.end <= source.len());
    }

    #[test]
    fn fenced_box_drawing_is_left_alone_and_diagrams_are_protected() {
        let fenced = "```\n┌──┐\n│ x │\n└──┘\n```\n";
        let blocks = apply_box_drawing(fenced, parse_blocks(fenced), true, true);
        assert!(matches!(blocks[0].kind, BlockKind::Code { .. }));

        let diagram = "┌──────┐\n│ note │\n│      │\n└──────┘\n";
        let blocks = apply_box_drawing(diagram, parse_blocks(diagram), false, true);
        match &blocks[0].kind {
            BlockKind::Code { language, text } => {
                assert_eq!(language.as_deref(), Some("box-drawing-diagram"));
                assert!(text.contains('┌'));
            }
            other => panic!("expected diagram, got {other:?}"),
        }
    }
}
