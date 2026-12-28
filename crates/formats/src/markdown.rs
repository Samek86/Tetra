#![expect(
    missing_docs,
    clippy::expect_used,
    clippy::match_same_arms,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::items_after_statements,
    reason = "ported from PoitoMark2; kept close to the original for diffing"
)]
// Ported from PoitoMark2 (same author, GPL-3.0-only). See THIRD_PARTY_NOTICES.md.

//! PoitoMark2 spike Markdown block parser.
//!
//! The parser turns pulldown-cmark's offset stream into a flat block list.
//! Every block keeps its source byte range so later stages can reuse it for
//! incremental reparse, inline editing, and scroll synchronization.

pub mod boxdraw;
pub mod source_edit;

pub use boxdraw::{apply_box_drawing, box_drawing_may_apply, contains_box_drawing};
pub use source_edit::{TableCellSource, TaskMarker, find_matches, table_cell_source, task_markers};

use std::collections::HashSet;
use std::fmt::Write as _;
use std::ops::Range;

use pulldown_cmark::{
    BlockQuoteKind, CodeBlockKind, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd,
};

pub type InlineContent = Vec<InlineSpan>;
pub type TableCell = InlineContent;
pub type TableRow = Vec<TableCell>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub source: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Heading {
        level: u8,
        spans: InlineContent,
    },
    Paragraph {
        spans: InlineContent,
    },
    ListItem {
        depth: u8,
        number: Option<u64>,
        spans: InlineContent,
    },
    TaskItem {
        depth: u8,
        checked: bool,
        spans: InlineContent,
    },
    Quote {
        children: Vec<Block>,
    },
    Callout {
        kind: CalloutKind,
        title: String,
        body: InlineContent,
        /// `+` or `-` immediately after the closing `]`.
        foldable: bool,
        /// The marker was `-`, so the body starts collapsed.
        collapsed: bool,
    },
    Code {
        language: Option<String>,
        text: String,
    },
    Mermaid {
        text: String,
    },
    Image {
        alt: String,
        dest: String,
        max_width: Option<u32>,
    },
    Table {
        headers: TableRow,
        alignments: Vec<CellAlign>,
        rows: Vec<TableRow>,
    },
    ThematicBreak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellAlign {
    Left,
    Center,
    Right,
}

impl CellAlign {
    pub fn from_pulldown(align: pulldown_cmark::Alignment) -> Self {
        match align {
            pulldown_cmark::Alignment::Center => Self::Center,
            pulldown_cmark::Alignment::Right => Self::Right,
            pulldown_cmark::Alignment::Left | pulldown_cmark::Alignment::None => Self::Left,
        }
    }

    pub fn css(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalloutKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl CalloutKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Note => "NOTE",
            Self::Tip => "TIP",
            Self::Important => "IMPORTANT",
            Self::Warning => "WARNING",
            Self::Caution => "CAUTION",
        }
    }

    /// Parses a `[!TYPE]` marker, accepting the inventory aliases and a fold
    /// character immediately after `]`. `+` is foldable and open, `-` is
    /// foldable and collapsed.
    fn from_marker(line: &str) -> Option<(Self, &str, bool, bool)> {
        let rest = line.strip_prefix("[!")?;
        let close = rest.find(']')?;
        let kind = match rest[..close].to_ascii_uppercase().as_str() {
            "NOTE" | "INFO" => Self::Note,
            "TIP" | "HINT" => Self::Tip,
            "IMPORTANT" => Self::Important,
            "WARNING" => Self::Warning,
            "CAUTION" | "DANGER" | "ERROR" => Self::Caution,
            _ => return None,
        };
        let after = &rest[close + 1..];
        let (foldable, collapsed, title) = if let Some(title) = after.strip_prefix('+') {
            (true, false, title)
        } else if let Some(title) = after.strip_prefix('-') {
            (true, true, title)
        } else {
            (false, false, after)
        };
        Some((kind, title.trim(), foldable, collapsed))
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub strikethrough: bool,
    /// `==highlight==` text. The markers are removed from the rendered text.
    pub highlight: bool,
    pub link: Option<String>,
    /// The span is image alt text; `link` holds the image source.
    pub image: bool,
    /// The link is a `[[wiki link]]`; `link` holds its destination.
    pub wiki_link: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineSpan {
    pub text: String,
    pub style: InlineStyle,
}

impl InlineSpan {
    pub fn plain_text(spans: &[Self]) -> String {
        spans.iter().map(|span| span.text.as_str()).collect()
    }
}

/// A paragraph whose text is only `[TOC]` (any ASCII case) is an embedded
/// table of contents, not body text.
pub fn is_embedded_toc(block: &Block) -> bool {
    let BlockKind::Paragraph { spans } = &block.kind else {
        return false;
    };
    InlineSpan::plain_text(spans)
        .trim()
        .eq_ignore_ascii_case("[TOC]")
}

/// Parse Markdown into a flat block list. GFM tables, task lists, and
/// strikethrough are enabled; raw HTML stays disabled (escaped by the parser).
pub fn parse_blocks(source: &str) -> Vec<Block> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_WIKILINKS);

    let events = Parser::new_ext(source, options)
        .into_offset_iter()
        .collect();
    let mut parser = BlockParser {
        source,
        events,
        pos: 0,
        depth: 0,
        inline_depth: 0,
        capture_image_ranges: false,
        image_ranges: Vec::new(),
    };
    let mut blocks = Vec::new();
    parser.parse_sequence(None, &mut blocks);
    blocks
}

/// Deepest container nesting the parser recurses into (quotes and lists).
/// Tetra deviation: PoitoMark2 has no cap; the app walks and drops the block
/// tree recursively, so deeply nested input could overflow the stack.
const MAX_DEPTH: usize = 64;

/// Deepest inline nesting (emphasis, links, image alt text) the parser
/// recurses into. Tetra deviation: PoitoMark2 has no cap; a file with tens of
/// thousands of nested `*x *x ...` or `![![...` overflowed the stack. Beyond
/// the cap the text is kept, flattened into the surrounding style.
const MAX_INLINE_DEPTH: usize = 64;

struct BlockParser<'a> {
    source: &'a str,
    events: Vec<(Event<'a>, Range<usize>)>,
    pos: usize,
    /// Current quote/list container nesting, capped at [`MAX_DEPTH`].
    depth: usize,
    /// Current inline nesting, capped at [`MAX_INLINE_DEPTH`].
    inline_depth: usize,
    /// Set while parsing a paragraph so each image keeps the source range of
    /// its own `![alt](dest)` syntax. List items and table cells leave this
    /// off; images there stay inline.
    capture_image_ranges: bool,
    image_ranges: Vec<Range<usize>>,
}

/// Span-level tags that [`BlockParser::parse_inline_until`] consumes.
/// A tight list item omits its paragraph, so one of these can be the first
/// event inside the item.
fn is_inline_tag(tag: &Tag<'_>) -> bool {
    matches!(
        tag,
        Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. }
    )
}

impl<'a> BlockParser<'a> {
    fn peek(&self) -> Option<&(Event<'a>, Range<usize>)> {
        self.events.get(self.pos)
    }

    fn next(&mut self) -> Option<(Event<'a>, Range<usize>)> {
        let event = self.events.get(self.pos).cloned();
        if event.is_some() {
            self.pos += 1;
        }
        event
    }

    fn parse_sequence(&mut self, end: Option<TagEnd>, out: &mut Vec<Block>) {
        while let Some((event, _)) = self.peek().cloned() {
            if let Event::End(tag) = event {
                if Some(tag) == end {
                    self.pos += 1;
                    return;
                }
                if end.is_some() {
                    return;
                }
                self.pos += 1;
                continue;
            }

            match event {
                Event::Start(Tag::Heading { level, .. }) => self.parse_heading(level, out),
                Event::Start(Tag::Paragraph) => self.parse_paragraph(out),
                Event::Start(Tag::BlockQuote(kind)) => self.parse_blockquote(kind, out),
                Event::Start(Tag::CodeBlock(kind)) => self.parse_code_block(kind, out),
                Event::Start(Tag::List(start)) => self.parse_list(start, 0, out),
                Event::Start(Tag::Table(alignments)) => {
                    let alignments = alignments
                        .iter()
                        .copied()
                        .map(CellAlign::from_pulldown)
                        .collect();
                    self.parse_table(alignments, out);
                }
                Event::Start(Tag::HtmlBlock) => self.parse_html_block(out),
                Event::Rule => {
                    let (_, source) = self.next().expect("rule event");
                    out.push(Block {
                        kind: BlockKind::ThematicBreak,
                        source,
                    });
                }
                Event::Start(_) => self.pos += 1,
                _ => self.pos += 1,
            }
        }
    }

    fn parse_heading(&mut self, level: HeadingLevel, out: &mut Vec<Block>) {
        let (_, source) = self.next().expect("heading start");
        let mut spans = Vec::new();
        self.parse_inline_until(TagEnd::Heading(level), InlineStyle::default(), &mut spans);
        apply_highlight_syntax(&mut spans);
        out.push(Block {
            kind: BlockKind::Heading {
                level: level as u8,
                spans,
            },
            source,
        });
    }

    fn parse_paragraph(&mut self, out: &mut Vec<Block>) {
        let (_, source) = self.next().expect("paragraph start");
        let mut spans = Vec::new();
        self.image_ranges.clear();
        self.capture_image_ranges = true;
        self.parse_inline_until(TagEnd::Paragraph, InlineStyle::default(), &mut spans);
        self.capture_image_ranges = false;
        let image_ranges = std::mem::take(&mut self.image_ranges);
        // Highlight after the split. Highlighting first can change how many
        // text spans surround an image, but each image span must stay paired
        // with the range captured above.
        if let Some(blocks) = split_image_paragraph(&spans, &image_ranges, source.clone()) {
            out.extend(blocks);
            return;
        }
        apply_highlight_syntax(&mut spans);
        let kind = image_block(&spans).unwrap_or(BlockKind::Paragraph { spans });
        out.push(Block { kind, source });
    }

    fn parse_blockquote(&mut self, kind: Option<BlockQuoteKind>, out: &mut Vec<Block>) {
        let (_, source) = self.next().expect("blockquote start");
        // Tetra deviation: beyond the nesting cap, consume the quote's events
        // and keep an empty quote instead of recursing.
        if self.depth >= MAX_DEPTH {
            self.skip_blockquote();
            out.push(Block {
                kind: BlockKind::Quote {
                    children: Vec::new(),
                },
                source,
            });
            return;
        }
        let mut children = Vec::new();
        self.depth += 1;
        self.parse_sequence(Some(TagEnd::BlockQuote(kind)), &mut children);
        self.depth -= 1;

        if let Some(Block {
            kind: BlockKind::Paragraph { spans },
            ..
        }) = children.first()
        {
            let (title_spans, mut body) = split_first_line(spans);
            let title_line = InlineSpan::plain_text(&title_spans);
            if let Some((callout_kind, title_rest, foldable, collapsed)) =
                CalloutKind::from_marker(title_line.trim())
            {
                for child in children.iter().skip(1) {
                    if !body.is_empty() {
                        push_span(&mut body, "\n", InlineStyle::default());
                    }
                    append_block_text(child, &mut body);
                }
                let title = if title_rest.is_empty() {
                    callout_kind.label().to_owned()
                } else {
                    title_rest.to_owned()
                };
                out.push(Block {
                    kind: BlockKind::Callout {
                        kind: callout_kind,
                        title,
                        body,
                        foldable,
                        collapsed,
                    },
                    source,
                });
                return;
            }
        }

        out.push(Block {
            kind: BlockKind::Quote { children },
            source,
        });
    }

    fn parse_code_block(&mut self, kind: CodeBlockKind<'_>, out: &mut Vec<Block>) {
        let (_, source) = self.next().expect("code block start");
        let is_fenced = matches!(kind, CodeBlockKind::Fenced(_));
        let language = match kind {
            CodeBlockKind::Fenced(info) => info
                .split([',', ' '])
                .next()
                .map(str::trim)
                .filter(|info| !info.is_empty())
                .map(str::to_string),
            CodeBlockKind::Indented => None,
        };

        let mut text = String::new();
        while let Some((event, _)) = self.next() {
            match event {
                Event::Text(chunk) => text.push_str(&chunk),
                Event::End(TagEnd::CodeBlock) => break,
                _ => {}
            }
        }
        if text.ends_with('\n') {
            text.pop();
        }

        let block_source = self.source.get(source.clone()).unwrap_or_default();
        let kind = if is_fenced && is_mermaid_fence(block_source) {
            BlockKind::Mermaid { text }
        } else {
            BlockKind::Code { language, text }
        };
        out.push(Block { kind, source });
    }

    /// Raw HTML blocks are kept as text so the exporter can escape them.
    /// HTML comments are removed, matching the preview preprocessor.
    fn parse_html_block(&mut self, out: &mut Vec<Block>) {
        let (_, source) = self.next().expect("html block start");
        let mut raw = String::new();
        while let Some((event, _)) = self.next() {
            match event {
                Event::Html(chunk) | Event::Text(chunk) => raw.push_str(&chunk),
                Event::End(TagEnd::HtmlBlock) => break,
                _ => {}
            }
        }

        let cleaned = strip_html_comments(&raw);
        let text = cleaned.strip_suffix('\n').unwrap_or(&cleaned);
        if text.trim().is_empty() {
            return;
        }
        let mut spans = Vec::new();
        let images = push_html_spans(&mut spans, &InlineStyle::default(), text);
        let kind = if images == 0 {
            BlockKind::Paragraph { spans }
        } else {
            image_block(&spans).unwrap_or(BlockKind::Paragraph { spans })
        };
        out.push(Block { kind, source });
    }

    fn parse_list(&mut self, start: Option<u64>, depth: u8, out: &mut Vec<Block>) {
        let (_, list_source) = self.next().expect("list start");
        // Tetra deviation: beyond the nesting cap, consume the list's events
        // and drop its nested structure instead of recursing.
        if self.depth >= MAX_DEPTH {
            self.skip_list();
            return;
        }
        self.depth += 1;
        let mut number = start;

        loop {
            match self.peek().cloned() {
                Some((Event::Start(Tag::Item), item_source)) => {
                    self.pos += 1;
                    let mut spans = Vec::new();
                    let mut task = None;
                    let mut children = Vec::new();

                    loop {
                        match self.peek().cloned() {
                            Some((Event::End(TagEnd::Item), _)) => {
                                self.pos += 1;
                                break;
                            }
                            Some((Event::TaskListMarker(checked), _)) => {
                                task = Some(checked);
                                self.pos += 1;
                            }
                            Some((Event::Start(Tag::Paragraph), _)) => {
                                self.pos += 1;
                                if let Some((Event::TaskListMarker(checked), _)) =
                                    self.peek().cloned()
                                {
                                    task = Some(checked);
                                    self.pos += 1;
                                }
                                self.parse_inline_until(
                                    TagEnd::Paragraph,
                                    InlineStyle::default(),
                                    &mut spans,
                                );
                            }
                            Some((Event::Start(Tag::List(nested_start)), _)) => {
                                self.parse_list(
                                    nested_start,
                                    depth.saturating_add(1),
                                    &mut children,
                                );
                            }
                            // A tight item has no paragraph wrapper, so the
                            // first event can be Strong, Emphasis, or a link.
                            // Those are inline, not nested blocks.
                            Some((Event::Start(tag), _)) if is_inline_tag(&tag) => {
                                if self.parse_inline_until(
                                    TagEnd::Item,
                                    InlineStyle::default(),
                                    &mut spans,
                                ) {
                                    break;
                                }
                            }
                            Some((Event::Start(_), _)) => {
                                self.parse_nested_block(&mut children);
                            }
                            Some((Event::End(_), _)) => self.pos += 1,
                            Some(_) => {
                                if self.parse_inline_until(
                                    TagEnd::Item,
                                    InlineStyle::default(),
                                    &mut spans,
                                ) {
                                    break;
                                }
                            }
                            None => break,
                        }
                    }

                    apply_highlight_syntax(&mut spans);
                    let kind = match task {
                        Some(checked) => BlockKind::TaskItem {
                            depth,
                            checked,
                            spans,
                        },
                        None => BlockKind::ListItem {
                            depth,
                            number,
                            spans,
                        },
                    };
                    out.push(Block {
                        kind,
                        source: item_source,
                    });
                    out.extend(children);
                    number = number.map(|value| value + 1);
                }
                Some((Event::End(TagEnd::List(_)), _)) => {
                    self.pos += 1;
                    break;
                }
                Some(_) => self.pos += 1,
                None => break,
            }
        }

        self.depth -= 1;
        let _ = list_source;
    }

    /// Consumes events up to the end of the blockquote opened by the caller.
    fn skip_blockquote(&mut self) {
        let mut nesting = 1usize;
        while let Some((event, _)) = self.next() {
            match event {
                Event::Start(Tag::BlockQuote(_)) => nesting += 1,
                Event::End(TagEnd::BlockQuote(_)) => {
                    nesting -= 1;
                    if nesting == 0 {
                        break;
                    }
                }
                _ => {}
            }
        }
    }

    /// Consumes events up to the end of the list opened by the caller.
    fn skip_list(&mut self) {
        let mut nesting = 1usize;
        while let Some((event, _)) = self.next() {
            match event {
                Event::Start(Tag::List(_)) => nesting += 1,
                Event::End(TagEnd::List(_)) => {
                    nesting -= 1;
                    if nesting == 0 {
                        break;
                    }
                }
                _ => {}
            }
        }
    }

    fn parse_nested_block(&mut self, out: &mut Vec<Block>) {
        match self.peek().cloned() {
            Some((Event::Start(Tag::Heading { level, .. }), _)) => self.parse_heading(level, out),
            Some((Event::Start(Tag::Paragraph), _)) => self.parse_paragraph(out),
            Some((Event::Start(Tag::BlockQuote(kind)), _)) => self.parse_blockquote(kind, out),
            Some((Event::Start(Tag::CodeBlock(kind)), _)) => self.parse_code_block(kind, out),
            Some((Event::Start(Tag::List(start)), _)) => self.parse_list(start, 0, out),
            Some((Event::Start(Tag::Table(alignments)), _)) => {
                let alignments = alignments
                    .iter()
                    .copied()
                    .map(CellAlign::from_pulldown)
                    .collect();
                self.parse_table(alignments, out);
            }
            Some(_) => self.pos += 1,
            None => {}
        }
    }

    fn parse_table(&mut self, alignments: Vec<CellAlign>, out: &mut Vec<Block>) {
        let (_, source) = self.next().expect("table start");
        let mut headers = Vec::new();
        let mut rows = Vec::new();

        loop {
            match self.peek().cloned() {
                Some((Event::Start(Tag::TableHead), _)) => {
                    self.pos += 1;
                    headers = self.parse_table_cells(TagEnd::TableHead);
                }
                Some((Event::Start(Tag::TableRow), _)) => {
                    self.pos += 1;
                    rows.push(self.parse_table_cells(TagEnd::TableRow));
                }
                Some((Event::End(TagEnd::Table), _)) => {
                    self.pos += 1;
                    break;
                }
                Some(_) => self.pos += 1,
                None => break,
            }
        }

        out.push(Block {
            kind: BlockKind::Table {
                headers,
                alignments,
                rows,
            },
            source,
        });
    }

    fn parse_table_cells(&mut self, end: TagEnd) -> TableRow {
        let mut cells = Vec::new();
        loop {
            match self.peek().cloned() {
                Some((Event::End(tag), _)) if tag == end => {
                    self.pos += 1;
                    break;
                }
                Some((Event::Start(Tag::TableCell), _)) => {
                    self.pos += 1;
                    let mut spans = Vec::new();
                    self.parse_inline_until(TagEnd::TableCell, InlineStyle::default(), &mut spans);
                    apply_highlight_syntax(&mut spans);
                    cells.push(spans);
                }
                Some(_) => self.pos += 1,
                None => break,
            }
        }
        cells
    }

    /// Returns true when `end` was consumed, false when a nested block starts.
    fn parse_inline_until(
        &mut self,
        end: TagEnd,
        style: InlineStyle,
        out: &mut Vec<InlineSpan>,
    ) -> bool {
        while let Some((event, _)) = self.peek().cloned() {
            match event {
                Event::End(tag) if tag == end => {
                    self.pos += 1;
                    return true;
                }
                Event::End(_) => return false,
                Event::Start(Tag::Strong) => {
                    self.pos += 1;
                    let mut nested = style.clone();
                    nested.bold = true;
                    self.parse_inline_nested(TagEnd::Strong, nested, out);
                }
                Event::Start(Tag::Emphasis) => {
                    self.pos += 1;
                    let mut nested = style.clone();
                    nested.italic = true;
                    self.parse_inline_nested(TagEnd::Emphasis, nested, out);
                }
                Event::Start(Tag::Strikethrough) => {
                    self.pos += 1;
                    let mut nested = style.clone();
                    nested.strikethrough = true;
                    self.parse_inline_nested(TagEnd::Strikethrough, nested, out);
                }
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    ..
                }) => {
                    self.pos += 1;
                    let mut nested = style.clone();
                    nested.link = Some(dest_url.to_string());
                    nested.wiki_link = matches!(link_type, LinkType::WikiLink { .. });
                    self.parse_inline_nested(TagEnd::Link, nested, out);
                }
                Event::Start(Tag::Image { dest_url, .. }) => {
                    let image_range = self.events[self.pos].1.clone();
                    self.pos += 1;
                    if self.inline_depth >= MAX_INLINE_DEPTH {
                        // Past the cap the picture is dropped and its alt text
                        // is flattened into the surrounding style instead of
                        // recursing into it (see [`MAX_INLINE_DEPTH`]).
                        self.flatten_inline(TagEnd::Image, &style, out);
                        continue;
                    }
                    let mut alt_spans = Vec::new();
                    self.inline_depth += 1;
                    self.parse_inline_until(TagEnd::Image, InlineStyle::default(), &mut alt_spans);
                    self.inline_depth -= 1;
                    apply_highlight_syntax(&mut alt_spans);
                    let alt: String = alt_spans.iter().map(|span| span.text.as_str()).collect();
                    let mut nested = style.clone();
                    nested.link = Some(dest_url.to_string());
                    nested.image = true;
                    if alt.is_empty() {
                        out.push(InlineSpan {
                            text: String::new(),
                            style: nested,
                        });
                    } else {
                        push_span(out, &alt, nested);
                    }
                    if self.capture_image_ranges {
                        self.image_ranges.push(image_range);
                    }
                }
                Event::Start(_) => return false,
                Event::Text(text) => {
                    push_span(out, &text, style.clone());
                    self.pos += 1;
                }
                Event::Code(code) => {
                    let mut nested = style.clone();
                    nested.code = true;
                    push_span(out, &code, nested);
                    self.pos += 1;
                }
                Event::SoftBreak | Event::HardBreak => {
                    push_span(out, "\n", style.clone());
                    self.pos += 1;
                }
                Event::TaskListMarker(_) => self.pos += 1,
                Event::Html(html) | Event::InlineHtml(html) => {
                    let cleaned = strip_html_comments(&html);
                    let images = push_html_spans(out, &style, &cleaned);
                    if self.capture_image_ranges && images > 0 {
                        let range = self.events[self.pos].1.clone();
                        for _ in 0..images {
                            self.image_ranges.push(range.clone());
                        }
                    }
                    self.pos += 1;
                }
                _ => self.pos += 1,
            }
        }
        false
    }

    /// [`Self::parse_inline_until`] one nesting level deeper, or flattened
    /// past [`MAX_INLINE_DEPTH`] so hostile nesting can't overflow the stack.
    fn parse_inline_nested(&mut self, end: TagEnd, style: InlineStyle, out: &mut Vec<InlineSpan>) {
        if self.inline_depth >= MAX_INLINE_DEPTH {
            self.flatten_inline(end, &style, out);
            return;
        }
        self.inline_depth += 1;
        self.parse_inline_until(end, style, out);
        self.inline_depth -= 1;
    }

    /// Consumes inline events up to `end` (whose start the caller already
    /// took) without recursing: nested emphasis, links and pictures lose
    /// their own styling and their text is kept in `style`. Stops before an
    /// end tag that isn't this subtree's, leaving it for the caller.
    fn flatten_inline(&mut self, end: TagEnd, style: &InlineStyle, out: &mut Vec<InlineSpan>) {
        let mut open: Vec<TagEnd> = Vec::new();
        while let Some((event, _)) = self.peek().cloned() {
            match event {
                Event::Start(Tag::Strong) => open.push(TagEnd::Strong),
                Event::Start(Tag::Emphasis) => open.push(TagEnd::Emphasis),
                Event::Start(Tag::Strikethrough) => open.push(TagEnd::Strikethrough),
                Event::Start(Tag::Link { .. }) => open.push(TagEnd::Link),
                Event::Start(Tag::Image { .. }) => open.push(TagEnd::Image),
                Event::Start(_) => return,
                Event::End(tag) => {
                    if open.last() == Some(&tag) {
                        open.pop();
                    } else if open.is_empty() && tag == end {
                        self.pos += 1;
                        return;
                    } else {
                        return;
                    }
                }
                Event::Text(text) => push_span(out, &text, style.clone()),
                Event::Code(code) => {
                    let mut nested = style.clone();
                    nested.code = true;
                    push_span(out, &code, nested);
                }
                Event::SoftBreak | Event::HardBreak => push_span(out, "\n", style.clone()),
                Event::Html(html) | Event::InlineHtml(html) => {
                    let cleaned = strip_html_comments(&html);
                    let images = push_html_spans(out, style, &cleaned);
                    if self.capture_image_ranges && images > 0 {
                        let range = self.events[self.pos].1.clone();
                        for _ in 0..images {
                            self.image_ranges.push(range.clone());
                        }
                    }
                }
                _ => {}
            }
            self.pos += 1;
        }
    }
}

struct HighlightMatch {
    open: Range<usize>,
    content: Range<usize>,
    close: Range<usize>,
}

/// Applies the PoitoMark `==highlight==` extension to inline text. Code spans
/// are barriers, so markers inside them stay literal, and a highlight cannot
/// span across a code span or a line break.
fn apply_highlight_syntax(spans: &mut Vec<InlineSpan>) {
    if !spans
        .iter()
        .any(|span| !span.style.code && span.text.contains("=="))
    {
        return;
    }

    let mut out = Vec::with_capacity(spans.len());
    let mut pending = Vec::new();
    for span in spans.drain(..) {
        if span.style.code {
            flush_highlight_spans(&mut pending, &mut out);
            out.push(span);
        } else {
            pending.push(span);
        }
    }
    flush_highlight_spans(&mut pending, &mut out);
    *spans = out;
}

fn flush_highlight_spans(pending: &mut Vec<InlineSpan>, out: &mut Vec<InlineSpan>) {
    if pending.is_empty() {
        return;
    }
    let text: String = pending.iter().map(|span| span.text.as_str()).collect();
    let matches = find_highlight_matches(&text);
    if matches.is_empty() {
        out.append(pending);
        return;
    }

    let mut boundaries = vec![0, text.len()];
    let mut offset = 0;
    for span in pending.iter() {
        offset += span.text.len();
        boundaries.push(offset);
    }
    for found in &matches {
        boundaries.extend([
            found.open.start,
            found.open.end,
            found.content.start,
            found.content.end,
            found.close.start,
            found.close.end,
        ]);
    }
    boundaries.sort_unstable();
    boundaries.dedup();

    // The non-empty spans with where each sits in `text`, in order. Windows
    // and matches both run left to right and no window straddles a span or
    // match edge (every edge is a boundary), so one advancing index into
    // each replaces rescanning all spans and matches per window, which was
    // quadratic on a paragraph of many styled `==...==` pieces.
    let mut pieces: Vec<(usize, usize, usize)> = Vec::with_capacity(pending.len());
    let mut offset = 0;
    for (index, span) in pending.iter().enumerate() {
        let end = offset + span.text.len();
        if end > offset {
            pieces.push((offset, end, index));
        }
        offset = end;
    }
    let mut piece = 0;
    let mut found_at = 0;
    for window in boundaries.windows(2) {
        let (start, end) = (window[0], window[1]);
        if start == end {
            continue;
        }
        while piece + 1 < pieces.len() && pieces[piece].1 <= start {
            piece += 1;
        }
        while found_at < matches.len() && matches[found_at].close.end <= start {
            found_at += 1;
        }
        // Matches don't overlap, so the first one not yet past is the only
        // one this window can sit in.
        let (is_marker, highlighted) = matches.get(found_at).map_or((false, false), |found| {
            (
                (found.open.start <= start && end <= found.open.end)
                    || (found.close.start <= start && end <= found.close.end),
                found.content.start <= start && end <= found.content.end,
            )
        });
        if is_marker {
            continue;
        }
        if let Some(&(span_start, span_end, index)) = pieces.get(piece)
            && span_start <= start
            && end <= span_end
        {
            let mut style = pending[index].style.clone();
            style.highlight |= highlighted;
            push_span(out, &text[start..end], style);
        }
    }
    pending.clear();
}

/// Matches the PoitoMark highlight rule: `==` delimiters around a run of
/// non-`=` characters on one line. Delimiter runs longer than two `=` are
/// literal, so `====` is not read as an opening or closing marker.
fn find_highlight_matches(text: &str) -> Vec<HighlightMatch> {
    let bytes = text.as_bytes();
    let mut matches = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'=' {
            index += 1;
            continue;
        }
        let run = equals_run(bytes, index);
        if run != 2 {
            index += run;
            continue;
        }

        let content_start = index + 2;
        if content_start >= bytes.len() || matches!(bytes[content_start], b'\n' | b'\r') {
            index += run;
            continue;
        }

        let mut cursor = content_start;
        let mut close = None;
        while cursor < bytes.len() {
            match bytes[cursor] {
                b'\n' | b'\r' => break,
                b'=' => {
                    if equals_run(bytes, cursor) == 2 {
                        close = Some(cursor);
                    }
                    break;
                }
                _ => cursor += 1,
            }
        }

        let Some(close_start) = close else {
            index += run;
            continue;
        };
        matches.push(HighlightMatch {
            open: index..content_start,
            content: content_start..close_start,
            close: close_start..close_start + 2,
        });
        index = close_start + 2;
    }
    matches
}

fn equals_run(bytes: &[u8], start: usize) -> usize {
    let mut end = start;
    while end < bytes.len() && bytes[end] == b'=' {
        end += 1;
    }
    end - start
}

/// Splits a paragraph that contains images into image blocks and the text
/// around them. A soft break between `![a](a.png)` and `![b](b.png)` is one
/// CommonMark paragraph; leaving it as inline text paints no image in the
/// preview. Whitespace-only gaps stay in a neighbor's source range so the
/// pieces stay ordered, disjoint, and cover `paragraph`.
fn split_image_paragraph(
    spans: &[InlineSpan],
    image_ranges: &[Range<usize>],
    paragraph: Range<usize>,
) -> Option<Vec<Block>> {
    let image_count = spans.iter().filter(|span| span.style.image).count();
    if image_count == 0 || image_count != image_ranges.len() {
        return None;
    }
    if image_ranges.iter().any(|range| {
        range.start < paragraph.start || range.end > paragraph.end || range.start > range.end
    }) {
        return None;
    }
    if image_ranges
        .windows(2)
        .any(|pair| pair[0].end > pair[1].start)
    {
        return None;
    }

    enum Piece {
        Text(Vec<InlineSpan>),
        Image {
            span: InlineSpan,
            range: Range<usize>,
        },
    }

    let mut pieces = Vec::new();
    let mut text = Vec::new();
    let mut image_index = 0usize;
    for span in spans {
        if span.style.image {
            if !text.is_empty() {
                pieces.push(Piece::Text(std::mem::take(&mut text)));
            }
            pieces.push(Piece::Image {
                span: span.clone(),
                range: image_ranges[image_index].clone(),
            });
            image_index += 1;
        } else {
            text.push(span.clone());
        }
    }
    if !text.is_empty() {
        pieces.push(Piece::Text(text));
    }

    let mut blocks = Vec::new();
    let mut cursor = paragraph.start;
    for index in 0..pieces.len() {
        let next_image_start = pieces[index + 1..].iter().find_map(|piece| match piece {
            Piece::Image { range, .. } => Some(range.start),
            Piece::Text(_) => None,
        });
        match &pieces[index] {
            Piece::Image { span, range } => {
                let end = range.end.clamp(cursor, paragraph.end);
                let (alt, max_width) = parse_image_alt(&span.text);
                let dest = span.style.link.clone().unwrap_or_default();
                blocks.push(Block {
                    kind: BlockKind::Image {
                        alt,
                        dest,
                        max_width,
                    },
                    source: cursor..end,
                });
                cursor = end;
            }
            Piece::Text(text_spans) => {
                let end = next_image_start
                    .unwrap_or(paragraph.end)
                    .clamp(cursor, paragraph.end);
                let mut text_spans = text_spans.clone();
                trim_edge_whitespace(&mut text_spans);
                let visible = text_spans
                    .iter()
                    .any(|span| span.text.chars().any(|ch| !ch.is_whitespace()));
                if visible {
                    apply_highlight_syntax(&mut text_spans);
                    blocks.push(Block {
                        kind: BlockKind::Paragraph { spans: text_spans },
                        source: cursor..end,
                    });
                    cursor = end;
                } else if let Some(previous) = blocks.last_mut() {
                    previous.source.end = end;
                    cursor = end;
                }
            }
        }
    }
    if cursor < paragraph.end
        && let Some(last) = blocks.last_mut()
    {
        last.source.end = paragraph.end;
    }
    let covers = !blocks.is_empty()
        && blocks[0].source.start == paragraph.start
        && blocks
            .last()
            .is_some_and(|block| block.source.end == paragraph.end)
        && blocks
            .windows(2)
            .all(|pair| pair[0].source.end == pair[1].source.start);
    covers.then_some(blocks)
}

/// Drops whitespace that only separates an image from the text beside it.
/// A soft break is its own span and then merges with the following text, so
/// `"\ncaption\n"` has to be trimmed inside the span, not by dropping spans.
fn trim_edge_whitespace(spans: &mut Vec<InlineSpan>) {
    while spans
        .first()
        .is_some_and(|span| span.text.chars().all(char::is_whitespace))
    {
        spans.remove(0);
    }
    if let Some(first) = spans.first_mut() {
        let trimmed = first.text.trim_start().to_string();
        if trimmed.len() != first.text.len() {
            first.text = trimmed;
        }
    }
    while spans
        .last()
        .is_some_and(|span| span.text.chars().all(char::is_whitespace))
    {
        spans.pop();
    }
    if let Some(last) = spans.last_mut() {
        let trimmed = last.text.trim_end().to_string();
        if trimmed.len() != last.text.len() {
            last.text = trimmed;
        }
    }
    spans.retain(|span| !span.text.is_empty());
}

/// Returns a standalone image block when every span belongs to one image.
fn image_block(spans: &[InlineSpan]) -> Option<BlockKind> {
    let first = spans.first()?;
    if !first.style.image {
        return None;
    }
    let dest = first.style.link.clone()?;
    if spans.len() != 1 {
        return None;
    }

    let (alt, max_width) = parse_image_alt(&InlineSpan::plain_text(spans));
    Some(BlockKind::Image {
        alt,
        dest,
        max_width,
    })
}

/// Splits the PoitoMark `|200` / `|200px` max-width suffix from an image alt.
/// Only a final integer from 1 to 4096 counts; `200x100` and `wide` stay in alt.
pub fn parse_image_alt(alt: &str) -> (String, Option<u32>) {
    let Some(pipe) = alt.rfind('|') else {
        return (alt.to_string(), None);
    };
    let (label, suffix) = alt.split_at(pipe);
    let suffix = suffix[1..].trim_end_matches(char::is_whitespace);
    let digits_end = suffix
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(suffix.len());
    if digits_end == 0 {
        return (alt.to_string(), None);
    }

    let (digits, rest) = suffix.split_at(digits_end);
    let rest = rest.trim_start_matches(char::is_whitespace);
    let rest = rest.strip_prefix("px").unwrap_or(rest);
    if !rest.trim().is_empty() {
        return (alt.to_string(), None);
    }

    let Ok(width) = digits.parse::<u32>() else {
        return (alt.to_string(), None);
    };
    if !(1..=4096).contains(&width) {
        return (alt.to_string(), None);
    }
    (label.to_string(), Some(width))
}

/// Returns the inventory display name for a fenced-code language chip.
///
/// This is presentation only: syntax lookup keeps using the original fence
/// info string. Unknown languages are returned unchanged.
pub fn language_display_name(language: &str) -> String {
    let language = language.trim();
    let name = match language.to_ascii_lowercase().as_str() {
        "cs" | "csharp" | "c#" => "C#",
        "cpp" | "c++" => "C++",
        "c" => "C",
        "js" | "javascript" | "jsx" => "JavaScript",
        "ts" | "typescript" | "tsx" => "TypeScript",
        "py" | "python" => "Python",
        "sh" | "shell" | "zsh" => "Shell",
        "bash" => "Bash",
        "yml" | "yaml" => "YAML",
        "md" | "markdown" | "mdx" => "Markdown",
        "ps1" | "powershell" => "PowerShell",
        "rb" | "ruby" => "Ruby",
        "kt" | "kotlin" => "Kotlin",
        "obj-c" | "objc" | "objective-c" => "Objective-C",
        "plaintext" | "text" | "txt" | "plain" | "none" => "Plain Text",
        "html" | "htm" => "HTML",
        "xml" => "XML",
        "css" => "CSS",
        "json" => "JSON",
        "sql" => "SQL",
        "docker" | "dockerfile" => "Dockerfile",
        "rs" | "rust" => "Rust",
        "go" => "Go",
        "java" => "Java",
        "php" => "PHP",
        "swift" => "Swift",
        _ => return language.to_owned(),
    };
    name.to_owned()
}

/// Mirrors PoitoMark's Mermaid fence rule: exactly three backticks, `mermaid`,
/// and a matching three-backtick closing line. Longer or tilde fences stay code.
fn is_mermaid_fence(block: &str) -> bool {
    let mut lines = block.lines();
    let Some(open) = lines.next() else {
        return false;
    };
    if !is_mermaid_open_line(open) {
        return false;
    }
    lines.any(is_mermaid_close_line)
}

fn is_mermaid_open_line(line: &str) -> bool {
    let rest = line.trim_start_matches([' ', '\t']);
    let Some(rest) = rest.strip_prefix("```") else {
        return false;
    };
    if rest.starts_with('`') {
        return false;
    }
    let rest = rest.trim_start_matches([' ', '\t']);
    let Some(rest) = rest.strip_prefix("mermaid") else {
        return false;
    };
    rest.trim_matches([' ', '\t']).is_empty()
}

fn is_mermaid_close_line(line: &str) -> bool {
    let rest = line.trim_start_matches([' ', '\t']);
    let Some(rest) = rest.strip_prefix("```") else {
        return false;
    };
    rest.trim_matches([' ', '\t']).is_empty()
}

fn push_span(out: &mut Vec<InlineSpan>, text: &str, style: InlineStyle) {
    if text.is_empty() {
        return;
    }
    if !style.image
        && let Some(last) = out.last_mut()
        && last.style == style
    {
        last.text.push_str(text);
        return;
    }
    out.push(InlineSpan {
        text: text.to_string(),
        style,
    });
}

fn split_first_line(spans: &[InlineSpan]) -> (Vec<InlineSpan>, Vec<InlineSpan>) {
    let mut first = Vec::new();
    let mut rest = Vec::new();
    let mut after_break = false;

    for span in spans {
        if after_break {
            rest.push(span.clone());
            continue;
        }
        if let Some(index) = span.text.find('\n') {
            if !span.text[..index].is_empty() {
                first.push(InlineSpan {
                    text: span.text[..index].to_string(),
                    style: span.style.clone(),
                });
            }
            if !span.text[index + 1..].is_empty() {
                rest.push(InlineSpan {
                    text: span.text[index + 1..].to_string(),
                    style: span.style.clone(),
                });
            }
            after_break = true;
        } else {
            first.push(span.clone());
        }
    }

    (first, rest)
}

fn append_block_text(block: &Block, out: &mut Vec<InlineSpan>) {
    let spans = match &block.kind {
        BlockKind::Heading { spans, .. }
        | BlockKind::Paragraph { spans }
        | BlockKind::ListItem { spans, .. }
        | BlockKind::TaskItem { spans, .. }
        | BlockKind::Callout { body: spans, .. } => Some(spans),
        _ => None,
    };
    if let Some(spans) = spans {
        for span in spans {
            push_span(out, &span.text, span.style.clone());
        }
    }
}

/// Remove `<!-- ... -->` comments, matching the preview preprocessor.
/// An unclosed comment is left as-is so it is escaped rather than swallowed.
fn strip_html_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let after_start = &rest[start + 4..];
        if let Some(end) = after_start.find("-->") {
            rest = &after_start[end + 3..];
        } else {
            out.push_str(&rest[start..]);
            return out;
        }
    }
    out.push_str(rest);
    out
}

/// Attributes of an HTML `<img>` tag, with entity decoding left to the caller.
struct HtmlImageAttributes {
    src: Option<String>,
    alt: Option<String>,
    width: Option<u32>,
}

/// Splits comment-stripped HTML into text and image spans. Returns how many
/// `<img>` tags became image spans.
fn push_html_spans(out: &mut Vec<InlineSpan>, style: &InlineStyle, html: &str) -> usize {
    let mut images = 0usize;
    let mut cursor = 0usize;
    let mut search = 0usize;
    while let Some((start, end)) = find_next_img_tag(html, search) {
        if start > cursor {
            push_span(out, &html[cursor..start], style.clone());
        }
        let attributes = parse_img_attributes(&html[start + 4..end - 1]);
        let mut nested = style.clone();
        nested.image = true;
        nested.link = Some(unescape_html(attributes.src.as_deref().unwrap_or_default()));
        let alt = unescape_html(attributes.alt.as_deref().unwrap_or_default());
        let mut text = alt.trim().to_owned();
        if let Some(width) = attributes.width {
            let _ = write!(text, "|{width}");
        }
        if text.is_empty() {
            out.push(InlineSpan {
                text,
                style: nested,
            });
        } else {
            push_span(out, &text, nested);
        }
        cursor = end;
        search = end;
        images += 1;
    }
    if cursor < html.len() {
        push_span(out, &html[cursor..], style.clone());
    }
    images
}

/// Finds the next `<img ...>` tag after `from`, returning its byte range.
fn find_next_img_tag(html: &str, from: usize) -> Option<(usize, usize)> {
    let mut search = from;
    while search < html.len() {
        let offset = html[search..].find('<')?;
        let start = search + offset;
        if let Some(end) = img_tag_end(html, start) {
            return Some((start, end));
        }
        search = start + 1;
    }
    None
}

/// End byte (after `>`) of the `<img ...>` tag starting at `start`.
fn img_tag_end(html: &str, start: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let name = html.get(start..start + 4)?;
    if !name.eq_ignore_ascii_case("<img") {
        return None;
    }
    let after = *bytes.get(start + 4)?;
    if !after.is_ascii_whitespace() && after != b'/' && after != b'>' {
        return None;
    }
    let mut quote = None;
    let mut index = start + 4;
    while let Some(&byte) = bytes.get(index) {
        match byte {
            b'"' | b'\'' if quote.is_none() => quote = Some(byte),
            b'>' if quote.is_none() => return Some(index + 1),
            byte if Some(byte) == quote => quote = None,
            _ => {}
        }
        index += 1;
    }
    None
}

fn parse_img_attributes(body: &str) -> HtmlImageAttributes {
    let bytes = body.as_bytes();
    let mut attributes = HtmlImageAttributes {
        src: None,
        alt: None,
        width: None,
    };
    let mut index = 0usize;
    while index < bytes.len() {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b'/') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let name_start = index;
        while index < bytes.len()
            && !bytes[index].is_ascii_whitespace()
            && bytes[index] != b'='
            && bytes[index] != b'/'
        {
            index += 1;
        }
        let name = &body[name_start..index];
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() || bytes[index] != b'=' {
            continue;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let mut value;
        if index < bytes.len() && matches!(bytes[index], b'"' | b'\'') {
            let quote = bytes[index];
            index += 1;
            let value_start = index;
            while index < bytes.len() && bytes[index] != quote {
                index += 1;
            }
            value = &body[value_start..index];
            if index < bytes.len() {
                index += 1;
            }
        } else {
            let value_start = index;
            while index < bytes.len() && !bytes[index].is_ascii_whitespace() {
                index += 1;
            }
            value = &body[value_start..index];
            // `<img src=x/>`: the slash closes the tag, not the value.
            if index == bytes.len() {
                value = value.strip_suffix('/').unwrap_or(value);
            }
        }
        if name.eq_ignore_ascii_case("src") && attributes.src.is_none() {
            attributes.src = Some(value.to_owned());
        } else if name.eq_ignore_ascii_case("alt") && attributes.alt.is_none() {
            attributes.alt = Some(value.to_owned());
        } else if name.eq_ignore_ascii_case("width") && attributes.width.is_none() {
            let trimmed = value.trim();
            if let Ok(width) = trimmed.parse::<u32>()
                && (1..=4096).contains(&width)
            {
                attributes.width = Some(width);
            }
        }
    }
    attributes
}

/// Decodes the HTML entities that appear in attribute values (`&amp;`, numeric
/// entities, and a few common named ones). Unknown entities stay verbatim.
fn unescape_html(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find(';') else {
            out.push('&');
            rest = after;
            continue;
        };
        if let Some(ch) = html_entity(&after[..end]) {
            out.push(ch);
            rest = &after[end + 1..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

fn html_entity(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let value = if let Some(hex) = number.strip_prefix(['x', 'X']) {
            u32::from_str_radix(hex, 16)
        } else {
            number.parse::<u32>()
        };
        return value.ok().and_then(char::from_u32);
    }
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        _ => None,
    }
}

/// A parsed Markdown file: its block tree and the source it came from.
#[derive(Clone, Debug)]
pub struct Doc {
    /// Top-level blocks in order, after box-drawing conversion.
    pub blocks: Vec<Block>,
    /// The original Markdown text.
    pub source: String,
}

/// Parses Markdown with box-drawing table conversion and diagram preservation
/// enabled.
#[must_use]
pub fn parse(source: &str) -> Doc {
    let blocks = apply_box_drawing(source, parse_blocks(source), true, true);
    Doc {
        blocks,
        source: source.to_owned(),
    }
}

/// Parses Markdown using `_placeholder` (kept for callers that passed an image
/// placeholder through the old parser).
#[must_use]
pub fn parse_with(source: &str, _placeholder: &str) -> Doc {
    parse(source)
}

impl Doc {
    /// The distinct sources (as written) of the pictures in this document that
    /// may be read from the file's folder, in order of appearance
    /// ([`local_image_path`]).
    #[must_use]
    pub fn local_images(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut seen = HashSet::new();
        for block in &self.blocks {
            if found.len() >= MAX_LOCAL_IMAGE_SOURCES {
                break;
            }
            collect_images(block, &mut found, &mut seen);
        }
        found
    }
}

/// Most distinct picture sources [`Doc::local_images`] collects. The loader
/// reads only the first few dozen that are actually in the folder; the cap
/// here, applied while collecting, keeps a document naming hundreds of
/// thousands of pictures from building that list (and deduping it by linear
/// scan) just to throw nearly all of it away.
const MAX_LOCAL_IMAGE_SOURCES: usize = 256;

fn add_local_image(dest: &str, found: &mut Vec<String>, seen: &mut HashSet<String>) {
    if found.len() >= MAX_LOCAL_IMAGE_SOURCES || seen.contains(dest) {
        return;
    }
    if local_image_path(dest).is_some() {
        seen.insert(dest.to_owned());
        found.push(dest.to_owned());
    }
}

fn add_inline_images(spans: &[InlineSpan], found: &mut Vec<String>, seen: &mut HashSet<String>) {
    for span in spans {
        if found.len() >= MAX_LOCAL_IMAGE_SOURCES {
            return;
        }
        if span.style.image
            && let Some(dest) = &span.style.link
        {
            add_local_image(dest, found, seen);
        }
    }
}

fn collect_images(block: &Block, found: &mut Vec<String>, seen: &mut HashSet<String>) {
    match &block.kind {
        BlockKind::Heading { spans, .. }
        | BlockKind::Paragraph { spans }
        | BlockKind::ListItem { spans, .. }
        | BlockKind::TaskItem { spans, .. }
        | BlockKind::Callout { body: spans, .. } => add_inline_images(spans, found, seen),
        BlockKind::Quote { children } => {
            for child in children {
                if found.len() >= MAX_LOCAL_IMAGE_SOURCES {
                    return;
                }
                collect_images(child, found, seen);
            }
        }
        BlockKind::Image { dest, .. } => add_local_image(dest, found, seen),
        BlockKind::Table { headers, rows, .. } => {
            for cell in headers.iter().chain(rows.iter().flatten()) {
                if found.len() >= MAX_LOCAL_IMAGE_SOURCES {
                    return;
                }
                add_inline_images(cell, found, seen);
            }
        }
        BlockKind::Code { .. } | BlockKind::Mermaid { .. } | BlockKind::ThematicBreak => {}
    }
}

/// Where a picture in a Markdown file may be read from: `src` as a path inside the file's own
/// folder (`img/a.png`, `./a.png`, `a%20b.png`, `img\a.png`), as components to join to that
/// folder. `None` for anything else: web addresses and other schemes (`https:`, `data:`), drive
/// letters and absolute or network paths, any `..`, and names Windows reads as devices (`nul`,
/// `con`...). Pure text work: it doesn't look at the disk.
#[must_use]
pub fn local_image_path(src: &str) -> Option<std::path::PathBuf> {
    // `a.png?raw=true` and `a.png#x` name the file before them.
    let src = src.trim();
    let src = src.split(['?', '#']).next().unwrap_or_default();
    let decoded = percent_decode(src)?;
    let unified = decoded.replace('\\', "/");
    if unified.starts_with('/') {
        return None;
    }
    let mut path = std::path::PathBuf::new();
    for part in unified.split('/') {
        match part {
            "" | "." => {}
            ".." => return None,
            _ => {
                if part.contains([':', '*', '?', '"', '<', '>', '|'])
                    || part.chars().any(char::is_control)
                    || part.ends_with(['.', ' '])
                    || is_device_name(part)
                {
                    return None;
                }
                path.push(part);
            }
        }
    }
    (path.components().count() > 0).then_some(path)
}

/// `%20` and the like decoded as UTF-8; `None` if what comes out isn't text.
fn percent_decode(text: &str) -> Option<String> {
    if !text.contains('%') {
        return Some(text.to_owned());
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = text.get(i + 1..i + 3)
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// A file name Windows opens as a device whatever the extension (`NUL.png`, `com1`).
fn is_device_name(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or_default().trim_end();
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (upper.len() == 4
        && (upper.starts_with("COM") || upper.starts_with("LPT"))
        && upper.as_bytes().get(3).is_some_and(u8::is_ascii_digit))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn only_block(source: &str) -> Block {
        let blocks = parse_blocks(source);
        assert_eq!(blocks.len(), 1, "expected one block, got {blocks:#?}");
        blocks.into_iter().next().unwrap()
    }

    #[test]
    fn callout_parses_note_marker_title_and_body() {
        let block = only_block("> [!NOTE] Title\n> note body **bold**\n> second line\n");
        match block.kind {
            BlockKind::Callout {
                kind,
                title,
                body,
                foldable,
                collapsed,
            } => {
                assert_eq!(kind, CalloutKind::Note);
                assert_eq!(title, "Title");
                assert_eq!(InlineSpan::plain_text(&body), "note body bold\nsecond line");
                assert!(body.iter().any(|span| span.style.bold));
                assert!(!foldable);
                assert!(!collapsed);
            }
            other => panic!("expected callout, got {other:?}"),
        }

        let untitled = only_block("> [!NOTE]\n> body\n");
        match untitled.kind {
            BlockKind::Callout { title, .. } => assert_eq!(title, "NOTE"),
            other => panic!("expected callout, got {other:?}"),
        }
    }

    #[test]
    fn callout_foldable_collapsed_marker() {
        let block = only_block("> [!TIP]- Folded title\n> hidden body\n");
        match block.kind {
            BlockKind::Callout {
                kind,
                title,
                body,
                foldable,
                collapsed,
            } => {
                assert_eq!(kind, CalloutKind::Tip);
                assert_eq!(title, "Folded title");
                assert!(foldable);
                assert!(collapsed);
                assert_eq!(InlineSpan::plain_text(&body), "hidden body");
            }
            other => panic!("expected callout, got {other:?}"),
        }

        let open = only_block("> [!WARNING]+ Open title\n> body\n");
        match open.kind {
            BlockKind::Callout {
                kind,
                title,
                foldable,
                collapsed,
                ..
            } => {
                assert_eq!(kind, CalloutKind::Warning);
                assert_eq!(title, "Open title");
                assert!(foldable);
                assert!(!collapsed);
            }
            other => panic!("expected callout, got {other:?}"),
        }
    }

    #[test]
    fn wiki_link_span_keeps_destination() {
        let block = only_block("[[note|Label]] and [[Page]]\n");
        let BlockKind::Paragraph { spans } = block.kind else {
            panic!("expected paragraph");
        };
        assert_eq!(InlineSpan::plain_text(&spans), "Label and Page");
        let label = spans
            .iter()
            .find(|span| span.text == "Label")
            .unwrap_or_else(|| panic!("missing Label span in {spans:#?}"));
        assert!(label.style.wiki_link);
        assert_eq!(label.style.link.as_deref(), Some("note"));
        let page = spans
            .iter()
            .find(|span| span.text == "Page")
            .unwrap_or_else(|| panic!("missing Page span in {spans:#?}"));
        assert!(page.style.wiki_link);
        assert_eq!(page.style.link.as_deref(), Some("Page"));
    }

    #[test]
    fn highlight_marks_inline_text_but_not_code() {
        let block = only_block("plain ==marked== and `==code==` and **bold ==both==**\n");
        let BlockKind::Paragraph { spans } = block.kind else {
            panic!("expected paragraph");
        };
        assert_eq!(
            InlineSpan::plain_text(&spans),
            "plain marked and ==code== and bold both"
        );
        let find = |text: &str| {
            spans
                .iter()
                .find(|span| span.text == text)
                .unwrap_or_else(|| panic!("missing span {text:?} in {spans:#?}"))
                .style
                .clone()
        };
        assert!(find("marked").highlight);
        assert!(!find("marked").code);
        assert!(find("both").highlight);
        assert!(find("both").bold);
        assert!(find("==code==").code);
        assert!(!find("==code==").highlight);
    }

    #[test]
    fn task_list_parses_checked_state() {
        let blocks = parse_blocks("- [ ] todo\n- [x] done\n");
        assert_eq!(blocks.len(), 2);
        match &blocks[0].kind {
            BlockKind::TaskItem { checked, spans, .. } => {
                assert!(!checked);
                assert_eq!(InlineSpan::plain_text(spans), "todo");
            }
            other => panic!("expected task item, got {other:?}"),
        }
        match &blocks[1].kind {
            BlockKind::TaskItem { checked, spans, .. } => {
                assert!(checked);
                assert_eq!(InlineSpan::plain_text(spans), "done");
            }
            other => panic!("expected task item, got {other:?}"),
        }
    }

    #[test]
    fn image_only_paragraph_becomes_image_block_with_max_width() {
        let block = only_block("![diagram|200](images/a.png)\n");
        match block.kind {
            BlockKind::Image {
                alt,
                dest,
                max_width,
            } => {
                assert_eq!(alt, "diagram");
                assert_eq!(dest, "images/a.png");
                assert_eq!(max_width, Some(200));
            }
            other => panic!("expected image block, got {other:?}"),
        }

        assert_eq!(parse_image_alt("a|200"), ("a".to_owned(), Some(200)));
        assert_eq!(parse_image_alt("a|200px"), ("a".to_owned(), Some(200)));
        assert_eq!(parse_image_alt("a|0"), ("a|0".to_owned(), None));
        assert_eq!(parse_image_alt("a|200x100"), ("a|200x100".to_owned(), None));
    }

    #[test]
    fn mermaid_fence_becomes_mermaid_block() {
        let source = "```mermaid\nflowchart LR\n A --> B\n```\n";
        let block = only_block(source);
        match block.kind {
            BlockKind::Mermaid { text } => assert_eq!(text, "flowchart LR\n A --> B"),
            other => panic!("expected mermaid block, got {other:?}"),
        }

        let longer = "````mermaid\nflowchart LR\n````\n";
        assert!(matches!(only_block(longer).kind, BlockKind::Code { .. }));
        let tilde = "~~~mermaid\nflowchart LR\n~~~\n";
        assert!(matches!(only_block(tilde).kind, BlockKind::Code { .. }));
    }

    #[test]
    fn embedded_toc_marker_is_case_insensitive() {
        let blocks = parse_blocks("# Title\n\n[TOC]\n\n[toc] extra\n");
        assert!(!is_embedded_toc(&blocks[0]));
        assert!(is_embedded_toc(&blocks[1]));
        assert!(!is_embedded_toc(&blocks[2]));

        let lower = parse_blocks("[toc]\n");
        assert!(is_embedded_toc(&lower[0]));
    }

    #[test]
    fn local_images_leave_out_web_and_outside_paths() {
        let doc = parse(
            "![a](a.png) ![b](../b.png) ![c](https://x.test/c.png) ![d](/d.png) ![e](C:\\e.png)\n\n\
             # Heading ![h](h.png)\n\n\
             > [!NOTE] T\n> - item ![q](q.png)\n\n\
             | h |\n|---|\n| ![t](t/f.png) |\n\n\
             - ![l](l.png)\n",
        );
        assert_eq!(
            doc.local_images(),
            ["a.png", "h.png", "q.png", "t/f.png", "l.png"]
        );
        assert!(doc.source.contains("![a](a.png)"));
    }

    #[test]
    fn inline_html_img_is_collected_and_becomes_an_image_span() {
        let doc = parse("See <img src=\"inline.png\" alt=\"Inline\"> here.\n");
        assert_eq!(doc.local_images(), ["inline.png"]);
        let block = only_block("# See <img src=\"inline.png\" alt=\"Inline\"> here\n");
        let BlockKind::Heading { spans, .. } = block.kind else {
            panic!("expected heading, got {block:#?}");
        };
        let image = spans
            .iter()
            .find(|span| span.style.image)
            .unwrap_or_else(|| panic!("missing image span in {spans:#?}"));
        assert_eq!(image.text, "Inline");
        assert_eq!(image.style.link.as_deref(), Some("inline.png"));
    }

    #[test]
    fn html_block_img_becomes_image_block() {
        let block = only_block("<img src=\"b.png\" alt=\"html picture\">\n");
        match block.kind {
            BlockKind::Image {
                alt,
                dest,
                max_width,
            } => {
                assert_eq!(alt, "html picture");
                assert_eq!(dest, "b.png");
                assert_eq!(max_width, None);
            }
            other => panic!("expected image block, got {other:?}"),
        }
        let doc = parse("<img src=\"b.png\" alt=\"html picture\">\n");
        assert_eq!(doc.local_images(), ["b.png"]);
    }

    #[test]
    fn html_img_unescapes_alt_and_takes_width_and_attribute_forms() {
        let block =
            only_block("<img width='200' SRC='img/a&amp;b.png' ALT='  diagram &lt;ok&gt;  '/>\n");
        match block.kind {
            BlockKind::Image {
                alt,
                dest,
                max_width,
            } => {
                assert_eq!(alt, "diagram <ok>");
                assert_eq!(dest, "img/a&b.png");
                assert_eq!(max_width, Some(200));
            }
            other => panic!("expected image block, got {other:?}"),
        }

        let bare = only_block("<IMG alt=label src=img/plain.png width=4096>\n");
        match bare.kind {
            BlockKind::Image {
                alt,
                dest,
                max_width,
            } => {
                assert_eq!(alt, "label");
                assert_eq!(dest, "img/plain.png");
                assert_eq!(max_width, Some(4096));
            }
            other => panic!("expected image block, got {other:?}"),
        }

        let invalid = only_block("<img src=\"a.png\" alt=\"a\" width=5000>\n");
        match invalid.kind {
            BlockKind::Image { alt, max_width, .. } => {
                assert_eq!(alt, "a");
                assert_eq!(max_width, None);
            }
            other => panic!("expected image block, got {other:?}"),
        }
    }

    #[test]
    fn html_img_keeps_remote_sources_out_of_local_images() {
        let doc = parse(
            "<img src=\"https://example.com/w.png\" alt=\"web\">\n\n\
             <img src=\"//srv/share/n.png\" alt=\"net\">\n\n\
             <img src=\"local.png\" alt=\"local\">\n",
        );
        assert_eq!(doc.local_images(), ["local.png"]);
        let remote = only_block("<img src=\"https://example.com/w.png\" alt=\"web\">\n");
        match remote.kind {
            BlockKind::Image { alt, dest, .. } => {
                assert_eq!(alt, "web");
                assert_eq!(dest, "https://example.com/w.png");
            }
            other => panic!("expected image block, got {other:?}"),
        }
    }

    #[test]
    fn only_paths_inside_the_folder_are_local_images() {
        let local = |src: &str| local_image_path(src).map(|p| p.to_string_lossy().into_owned());
        let in_img = |name: &str| {
            std::path::Path::new("img")
                .join(name)
                .to_string_lossy()
                .into_owned()
        };
        assert_eq!(local("a.png").as_deref(), Some("a.png"));
        assert_eq!(local("./img/a.png"), Some(in_img("a.png")));
        assert_eq!(local(r"img\a b.png"), Some(in_img("a b.png")));
        assert_eq!(local("my%20pic.png").as_deref(), Some("my pic.png"));
        assert_eq!(local("a.png?raw=true").as_deref(), Some("a.png"));
        for outside in [
            "../a.png",
            "img/../../a.png",
            "img/%2e%2e/a.png",
            "/a.png",
            r"\a.png",
            r"\\server\share\a.png",
            r"C:\a.png",
            "C:/a.png",
            "file:///C:/a.png",
            "http://example.com/a.png",
            "https://example.com/a.png",
            "//example.com/a.png",
            "data:image/png;base64,AAAA",
            "nul.png",
            "img/COM1.png",
            "a.png::$DATA",
            "",
            "#top",
            ".",
        ] {
            assert_eq!(local(outside), None, "{outside}");
        }
    }

    #[test]
    fn deep_blockquote_nesting_is_capped_without_hanging() {
        let source = format!("{}deep\n", "> ".repeat(200));
        let doc = parse(&source);
        let mut depth = 0usize;
        let mut block = doc.blocks.first().expect("block");
        while let BlockKind::Quote { children } = &block.kind {
            depth += 1;
            match children.first() {
                Some(child) => block = child,
                None => break,
            }
        }
        assert!(depth <= MAX_DEPTH + 1, "depth {depth}");
    }

    /// Nested emphasis and image alt text used to recurse once per level: a
    /// few thousand levels overflowed the stack and aborted the app. Past
    /// the cap the text is flattened, not lost.
    #[test]
    fn deep_inline_nesting_is_capped_without_crashing() {
        let emphasis = format!("{}y{}\n", "*x ".repeat(100_000), " x*".repeat(100_000));
        let doc = parse(&emphasis);
        let text: String = doc
            .blocks
            .iter()
            .filter_map(|block| match &block.kind {
                BlockKind::Paragraph { spans } => Some(InlineSpan::plain_text(spans)),
                _ => None,
            })
            .collect();
        assert!(text.contains('y'), "flattened text kept");
        assert!(text.matches('x').count() > 100_000, "inner text kept");

        let alt = format!("{}x{}\n", "![".repeat(100_000), "](a.png)".repeat(100_000));
        let doc = parse(&alt);
        assert!(!doc.blocks.is_empty());
        // Only the pictures above the cap survive as pictures.
        assert!(doc.local_images().len() <= 1);

        for source in [
            format!("{}y{}\n", "**x ".repeat(20_000), " x**".repeat(20_000)),
            format!("{}y{}\n", "~~x ".repeat(20_000), " x~~".repeat(20_000)),
            format!(
                "{}x{}\n",
                "[![".repeat(20_000),
                "](a.png)](https://example.test)".repeat(20_000)
            ),
        ] {
            assert!(!parse(&source).blocks.is_empty());
        }
    }

    #[test]
    fn local_images_are_deduped_and_capped_while_collecting() {
        let mut source = String::from("![a](0.png) ![a](0.png) ![a](0.png)\n\n");
        for i in 0..300 {
            use std::fmt::Write as _;
            let _ = write!(source, "![x]({i}.png) ");
        }
        source.push('\n');
        let found = parse(&source).local_images();
        assert_eq!(found.len(), MAX_LOCAL_IMAGE_SOURCES);
        assert_eq!(found.iter().filter(|src| *src == "0.png").count(), 1);
        assert_eq!(found[0], "0.png");
    }

    #[test]
    fn highlight_spans_styles_and_many_matches() {
        let span = |text: &str, style: InlineStyle| InlineSpan {
            text: text.to_owned(),
            style,
        };
        let bold = InlineStyle {
            bold: true,
            ..InlineStyle::default()
        };
        let code = InlineStyle {
            code: true,
            ..InlineStyle::default()
        };
        let mut spans = vec![
            span("a ==b", InlineStyle::default()),
            span("c", bold.clone()),
            span("d== e ==f== g", InlineStyle::default()),
            span("==h==", code),
            span(" i", InlineStyle::default()),
        ];
        apply_highlight_syntax(&mut spans);
        assert_eq!(InlineSpan::plain_text(&spans), "a bcd e f g==h== i");
        let highlighted: String = spans
            .iter()
            .filter(|span| span.style.highlight)
            .map(|span| span.text.as_str())
            .collect();
        assert_eq!(highlighted, "bcdf");
        assert!(
            spans
                .iter()
                .any(|span| span.text == "c" && span.style.bold && span.style.highlight)
        );

        // Many matches over many spans: the indexed flush keeps each one.
        let mut spans: Vec<InlineSpan> = (0..2_000)
            .map(|i| {
                span(
                    &format!("==v{i}== "),
                    if i % 2 == 0 {
                        InlineStyle::default()
                    } else {
                        bold.clone()
                    },
                )
            })
            .collect();
        apply_highlight_syntax(&mut spans);
        assert_eq!(
            spans.iter().filter(|span| span.style.highlight).count(),
            2_000
        );
        assert!(InlineSpan::plain_text(&spans).contains("v1999"));
    }
}
