//! The editor: the Markdown source, styled live.
//!
//! Typing `# Title` shows a title-sized line, `**bold**` shows bold, and so
//! on — the markers stay in the text (Typora's "source with styles" mode).
//! The styling is one [`LayoutJob`] with a section per span, built by a small
//! scanner and cached until the text or the wrap width changes.

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{FontId, Galley, Stroke, TextFormat, Ui};
use fastframe_fonts::Weight;

/// The editor's body size, in points. Headings and code scale from it.
const BODY_SIZE: f32 = 16.0;

/// The editor's layout cache.
///
/// egui calls the layouter at least once per frame; the cache keeps an
/// unchanged frame from rebuilding the whole job.
#[derive(Default)]
pub struct Editor {
    /// The text and wrap width the cached galley was built for.
    laid_out_for: Option<(String, f32)>,
    /// The cached layout.
    galley: Option<Arc<Galley>>,
}

impl Editor {
    pub fn new() -> Self {
        Self::default()
    }

    /// The galley for the text, reused when neither the text nor the width
    /// changed since last frame.
    pub(crate) fn galley_for(&mut self, ui: &Ui, text: &str, wrap_width: f32) -> Arc<Galley> {
        if let (Some((source, width)), Some(galley)) = (&self.laid_out_for, &self.galley)
            && source == text
            && *width == wrap_width
        {
            return galley.clone();
        }
        let job = build_job(ui, text, wrap_width);
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        self.laid_out_for = Some((text.to_owned(), wrap_width));
        self.galley = Some(Arc::clone(&galley));
        galley
    }
}

/// One styled stretch: its first character, how many characters it covers,
/// and the look. `start + len` is counted in characters, which is what the
/// galley's cursor math indexes.
struct Span {
    start: usize,
    len: usize,
    style: Style,
}

impl Span {
    fn new(start: usize, len: usize, style: Style) -> Self {
        Self { start, len, style }
    }
}

/// The looks the editor draws.
#[derive(Clone, Copy, PartialEq)]
enum Style {
    Plain,
    Heading(usize),
    Bold,
    Italic,
    Code,
    Strike,
    LinkText,
    LinkUrl,
    Quote,
    Fence,
    Rule,
    Marker,
}

/// Builds the whole document's layout job, one line at a time.
fn build_job(ui: &Ui, text: &str, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob {
        wrap: TextWrapping {
            max_width: wrap_width,
            ..TextWrapping::default()
        },
        ..LayoutJob::default()
    };

    let visuals = ui.visuals().clone();
    let mut in_fence = false;

    for line in text.split_inclusive('\n') {
        for span in line_spans(line, &mut in_fence) {
            let format = format_for(span.style, &visuals);
            let segment: String = line.chars().skip(span.start).take(span.len).collect();
            job.append(&segment, 0.0, format);
        }
    }

    job
}

/// One line's spans, tiling it from start to end.
fn line_spans(line: &str, in_fence: &mut bool) -> Vec<Span> {
    let chars: Vec<char> = line.chars().collect();
    let trimmed = line.trim();

    // Fenced code: the fence lines and everything inside them.
    if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
        *in_fence = !*in_fence;
        return vec![Span::new(0, chars.len(), Style::Fence)];
    }
    if *in_fence {
        return vec![Span::new(0, chars.len(), Style::Code)];
    }

    // Headings: 1-6 `#`, then a space (or the end of the line). The whole
    // line takes the heading's look.
    if let Some(level) = heading_level(trimmed) {
        return vec![Span::new(0, chars.len(), Style::Heading(level))];
    }

    // Horizontal rules.
    if is_rule(trimmed) {
        return vec![Span::new(0, chars.len(), Style::Rule)];
    }

    // A quote's `>` prefix gets the marker look, the body keeps scanning.
    let quote_prefix = quote_marker_len(&chars);
    let mut spans = Vec::new();
    if quote_prefix > 0 {
        spans.push(Span::new(0, quote_prefix, Style::Marker));
    }
    let body = &chars[quote_prefix..];

    // The list marker ("- ", "12. ") gets the marker look too.
    let marker_len = list_marker_len(body);
    if marker_len > 0 {
        spans.push(Span::new(quote_prefix, marker_len, Style::Marker));
    }

    let rest = &body[marker_len..];
    let base = if quote_prefix > 0 {
        Style::Quote
    } else {
        Style::Plain
    };
    spans.extend(inline_spans(rest, quote_prefix + marker_len, base));
    fill_gaps(&mut spans, chars.len(), base);
    spans
}

/// How many characters a leading `>` quote marker takes, including the
/// spaces after each `>` (">> text" is 3, "> text" is 2).
fn quote_marker_len(chars: &[char]) -> usize {
    let mut len = 0;
    loop {
        match chars.get(len) {
            Some('>') => len += 1,
            Some(' ') if len > 0 => len += 1,
            _ => return len,
        }
    }
}

/// How many characters a line-leading list marker takes ("- ", "12. "), or 0.
fn list_marker_len(chars: &[char]) -> usize {
    let Some(first) = chars.first() else {
        return 0;
    };
    let bullet = |marker_len: usize| -> usize {
        let mut after = marker_len;
        while after < chars.len() && chars[after] == ' ' {
            after += 1;
        }
        after
    };
    if matches!(first, '-' | '*' | '+') {
        return if chars.get(1) == Some(&' ') {
            bullet(1)
        } else {
            0
        };
    }
    let mut digits = 0;
    while digits < chars.len() && chars[digits].is_ascii_digit() {
        digits += 1;
    }
    if digits > 0 && chars.get(digits) == Some(&'.') && chars.get(digits + 1) == Some(&' ') {
        return bullet(digits + 1);
    }
    0
}

/// The heading level a line opens with, 1-6, or None.
fn heading_level(trimmed: &str) -> Option<usize> {
    let level = trimmed.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&level) {
        let rest = &trimmed[level..];
        if rest.is_empty() || rest.starts_with(' ') {
            return Some(level);
        }
    }
    None
}

/// Whether the line is a horizontal rule.
fn is_rule(trimmed: &str) -> bool {
    !trimmed.is_empty()
        && trimmed.chars().all(|c| matches!(c, '-' | '*' | '_' | ' '))
        && trimmed.chars().filter(|c| *c != ' ').count() >= 3
}

/// The inline markers inside a line's body: bold, italic, code,
/// strikethrough and links. `offset` is where the body starts in the line.
///
/// The markers themselves get [`Style::Marker`] (dimmed), the text between
/// them gets the marker's style, and everything else stays `base`.
fn inline_spans(chars: &[char], offset: usize, base: Style) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut plain_start = 0usize;
    let mut i = 0usize;

    while i < chars.len() {
        let Some(construction) = construct_at(chars, i) else {
            i += 1;
            continue;
        };
        push_plain(&mut spans, plain_start + offset, i + offset, base);
        spans.extend(
            construction
                .spans
                .iter()
                .map(|(start, len, style)| Span::new(start + offset, *len, *style)),
        );
        i = construction.end;
        plain_start = i;
    }
    push_plain(&mut spans, plain_start + offset, chars.len() + offset, base);
    spans
}

/// One inline construct: the spans it draws and where it ends.
struct Construct {
    end: usize,
    spans: Vec<(usize, usize, Style)>,
}

impl Construct {
    fn spans(end: usize, spans: Vec<(usize, usize, Style)>) -> Option<Self> {
        (!spans.is_empty()).then_some(Self { end, spans })
    }
}

/// The inline construct opening at `at`, if any.
fn construct_at(chars: &[char], at: usize) -> Option<Construct> {
    let marker = *chars.get(at)?;
    let span = |start: usize, len: usize, style: Style| (start, len, style);

    match marker {
        '`' => {
            let close = chars[at + 1..].iter().position(|c| *c == '`')? + at + 1;
            Construct::spans(
                close + 1,
                vec![
                    span(at, 1, Style::Marker),
                    span(at + 1, close - at - 1, Style::Code),
                    span(close, 1, Style::Marker),
                ],
            )
        }
        '~' if chars.get(at + 1) == Some(&'~') => {
            let close = find_marker(chars, at + 2, '~', true)?;
            Construct::spans(
                close + 2,
                vec![
                    span(at, 2, Style::Marker),
                    span(at + 2, close - at - 2, Style::Strike),
                    span(close, 2, Style::Marker),
                ],
            )
        }
        '*' | '_' => {
            let double = chars.get(at + 1) == Some(&marker);
            let marker_len = if double { 2 } else { 1 };
            // An underscore between word characters is inside a word, not a
            // marker (snake_case, some_variable).
            if marker == '_' && !double {
                let before = at.checked_sub(1).map(|i| chars[i].is_alphanumeric());
                let after = chars.get(at + 1).map(|c| c.is_alphanumeric());
                if before == Some(true) && after == Some(true) {
                    return None;
                }
            }
            let close = find_marker(chars, at + marker_len, marker, double)?;
            let content = close - at - marker_len;
            if content == 0 {
                return None;
            }
            let style = if double { Style::Bold } else { Style::Italic };
            Construct::spans(
                close + marker_len,
                vec![
                    span(at, marker_len, Style::Marker),
                    span(at + marker_len, content, style),
                    span(close, marker_len, Style::Marker),
                ],
            )
        }
        '[' => {
            let close = chars[at + 1..].iter().position(|c| c == &']')? + at + 1;
            if close == at + 1 || chars.get(close + 1) != Some(&'(') {
                return None;
            }
            let url_close = chars[close + 2..].iter().position(|c| c == &')')? + close + 2;
            if url_close == close + 2 {
                return None;
            }
            Construct::spans(
                url_close + 1,
                vec![
                    span(at, 1, Style::Marker),
                    span(at + 1, close - at - 1, Style::LinkText),
                    span(close, 1, Style::Marker),
                    span(close + 1, url_close - close - 1, Style::LinkUrl),
                    span(url_close, 1, Style::Marker),
                ],
            )
        }
        _ => None,
    }
}

/// The index of the closing marker at or after `from`: a doubled marker for
/// `**bold**` and `~~strike~~`, a lone one for `*italic*`.
fn find_marker(chars: &[char], from: usize, marker: char, double: bool) -> Option<usize> {
    if from > chars.len() {
        return None;
    }
    for at in from..chars.len() {
        if chars[at] != marker {
            continue;
        }
        if (chars.get(at + 1) == Some(&marker)) == double {
            return Some(at);
        }
    }
    None
}

/// Pushes the plain stretch between two indices, when there is one.
fn push_plain(spans: &mut Vec<Span>, from: usize, to: usize, base: Style) {
    if to > from {
        spans.push(Span::new(from, to - from, base));
    }
}

/// Fills the gaps between spans so a line is fully covered, in order.
fn fill_gaps(spans: &mut Vec<Span>, total: usize, base: Style) {
    spans.sort_by_key(|span| span.start);
    let mut filled = Vec::with_capacity(spans.len() + 2);
    let mut cursor = 0usize;
    for span in spans.drain(..) {
        if span.start > cursor {
            filled.push(Span::new(cursor, span.start - cursor, base));
        }
        cursor = span.start + span.len;
        filled.push(span);
    }
    if cursor < total {
        filled.push(Span::new(cursor, total - cursor, base));
    }
    *spans = filled;
}

/// The [`TextFormat`] a style draws with, from the theme's visuals.
fn format_for(style: Style, visuals: &egui::Visuals) -> TextFormat {
    let text = visuals.text_color();
    let strong = visuals.strong_text_color();
    let weak = visuals.weak_text_color();
    let accent = visuals.hyperlink_color;
    let faint = visuals.faint_bg_color;
    let deep = visuals.extreme_bg_color;
    let underline = Stroke::new(1.0, accent);

    let regular = Weight::Regular.font_id(BODY_SIZE);

    match style {
        Style::Plain => TextFormat {
            font_id: regular,
            color: text,
            ..TextFormat::default()
        },
        Style::Heading(level) => {
            let size = match level {
                1 => BODY_SIZE * 1.8,
                2 => BODY_SIZE * 1.5,
                3 => BODY_SIZE * 1.3,
                4 => BODY_SIZE * 1.15,
                5 => BODY_SIZE * 1.05,
                _ => BODY_SIZE,
            };
            TextFormat {
                font_id: Weight::SemiBold.font_id(size),
                color: strong,
                ..TextFormat::default()
            }
        }
        Style::Bold => TextFormat {
            font_id: Weight::Bold.font_id(BODY_SIZE),
            color: text,
            ..TextFormat::default()
        },
        Style::Italic => TextFormat {
            font_id: regular,
            color: text,
            italics: true,
            ..TextFormat::default()
        },
        Style::Code => TextFormat {
            font_id: FontId::monospace(BODY_SIZE * 0.92),
            color: text,
            background: deep,
            ..TextFormat::default()
        },
        Style::Strike => TextFormat {
            font_id: regular,
            color: weak,
            strikethrough: Stroke::new(1.0, weak),
            ..TextFormat::default()
        },
        Style::LinkText => TextFormat {
            font_id: regular,
            color: accent,
            underline,
            ..TextFormat::default()
        },
        Style::LinkUrl => TextFormat {
            font_id: FontId::monospace(BODY_SIZE * 0.85),
            color: weak,
            ..TextFormat::default()
        },
        Style::Quote => TextFormat {
            font_id: regular,
            color: weak,
            italics: true,
            background: faint,
            ..TextFormat::default()
        },
        Style::Fence => TextFormat {
            font_id: FontId::monospace(BODY_SIZE * 0.92),
            color: weak,
            background: deep,
            ..TextFormat::default()
        },
        Style::Rule => TextFormat {
            font_id: regular,
            color: weak,
            ..TextFormat::default()
        },
        Style::Marker => TextFormat {
            font_id: regular,
            color: weak,
            ..TextFormat::default()
        },
    }
}
