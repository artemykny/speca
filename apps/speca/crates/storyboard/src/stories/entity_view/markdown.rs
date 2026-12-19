use std::ops::Range;

use components::Theme;
use gpui::{Div, FontWeight, HighlightStyle, SharedString, StyledText, div, prelude::*, px};

#[derive(Debug, PartialEq)]
enum Mark {
    Strong,
    Code,
}

impl Mark {
    fn width(&self) -> usize {
        match self {
            Self::Strong => 2,
            Self::Code => 1,
        }
    }
}

// Keep unsupported and unfinished markup visible while previewing the sample fields.
fn inline(mut source: &str) -> (String, Vec<(Range<usize>, Mark)>) {
    let mut text = String::new();
    let mut marks = Vec::new();
    while let Some(c) = source.chars().next() {
        let delimiter = match c {
            '*' => "**",
            '_' => "__",
            '`' => "`",
            _ => "",
        };
        if !delimiter.is_empty()
            && let Some(rest) = source.strip_prefix(delimiter)
            && let Some((span, tail)) = rest.split_once(delimiter)
            && !span.trim().is_empty()
        {
            let start = text.len();
            text.push_str(span);
            let mark = if c == '`' { Mark::Code } else { Mark::Strong };
            marks.push((start..text.len(), mark));
            source = tail;
        } else {
            text.push(c);
            source = &source[c.len_utf8()..];
        }
    }
    (text, marks)
}

fn heading(line: &str) -> Option<&str> {
    let title = line.trim_start_matches('#');
    ((1..=6).contains(&(line.len() - title.len())) && title.starts_with(' '))
        .then(|| title.trim_start_matches([' ', '\t']))
}

fn item(line: &str) -> Option<&str> {
    line.strip_prefix(['-', '*', '+'])?.strip_prefix(' ')
}

// Each span records one transformation. Bytes between spans are copied verbatim.
struct Span {
    raw: Range<usize>,
    shown: Range<usize>,
    delimiter: usize,
}

#[derive(Default)]
pub(super) struct Document {
    pub text: String,
    pub highlights: Vec<(Range<usize>, HighlightStyle)>,
    pub fonts: Vec<(Range<usize>, SharedString)>,
    source: String,
    spans: Vec<Span>,
    len: usize,
}

impl Document {
    pub fn new(source: &str, t: Theme) -> Self {
        let mut doc = Self::project(source, Some(t));
        doc.source = source.into();
        doc
    }

    fn project(source: &str, t: Option<Theme>) -> Self {
        let mut doc = Self::default();
        let mut offset = 0;
        for line in source.split_inclusive('\n') {
            let title = heading(line);
            let content = title.or_else(|| item(line)).unwrap_or(line);
            let start = doc.text.len();
            let prefix = line.len() - content.len();
            if prefix > 0 {
                if title.is_none() {
                    doc.text.push_str("•  ");
                }
                doc.spans.push(Span {
                    raw: offset..offset + prefix,
                    shown: start..doc.text.len(),
                    delimiter: 0,
                });
            }
            doc.push_inline(content, offset + prefix, title.is_some(), t);
            offset += line.len();
        }
        doc.len = doc.text.len();
        doc
    }

    fn push_inline(&mut self, content: &str, mut raw: usize, title: bool, t: Option<Theme>) {
        let start = self.text.len();
        let (text, marks) = inline(content);
        if title && t.is_some() {
            let end = start + text.trim_end_matches(['\n', '\r']).len();
            if end > start {
                self.highlights.push((
                    start..end,
                    HighlightStyle {
                        font_weight: Some(FontWeight::SEMIBOLD),
                        ..Default::default()
                    },
                ));
            }
        }
        self.text.push_str(&text);
        for (range, mark) in marks {
            let delimiter = mark.width();
            let shown = start + range.start..start + range.end;
            self.spans.push(Span {
                raw: raw + range.start..raw + range.end + 2 * delimiter,
                shown: shown.clone(),
                delimiter,
            });
            raw += delimiter * 2;
            let Some(t) = t else { continue };
            let mut style = HighlightStyle::default();
            match mark {
                Mark::Strong => style.font_weight = Some(FontWeight::SEMIBOLD),
                Mark::Code => {
                    let mono = if cfg!(target_os = "macos") {
                        "Menlo"
                    } else {
                        "monospace"
                    };
                    style.color = Some(t.foreground);
                    self.fonts.push((shown.clone(), mono.into()));
                }
            }
            if !title {
                self.highlights.push((shown, style));
            }
        }
    }

    // When cutting across a formatted run, close or reopen the surviving part.
    // The bullet and its spacing form a single editable prefix.
    fn cut(&self, pos: usize, right: bool) -> (usize, &str) {
        let mut raw = pos;
        for span in &self.spans {
            if pos < span.shown.start {
                break;
            }
            if pos < span.shown.end {
                if pos == span.shown.start {
                    return (span.raw.start, "");
                }
                if span.delimiter == 0 {
                    return (if right { span.raw.end } else { span.raw.start }, "");
                }
                let body = span.raw.start + span.delimiter;
                return (
                    body + (pos - span.shown.start),
                    &self.source[span.raw.start..body],
                );
            }
            raw = span.raw.end + (pos - span.shown.end);
        }
        (raw, "")
    }

    pub fn replace(&self, range: Range<usize>, inserted: &str) -> (String, usize) {
        if range.end > self.len || range.start > range.end {
            return (self.source.clone(), self.len);
        }
        let mut updated = self.source.clone();
        let in_mark = self.spans.iter().find(|s| {
            s.delimiter > 0
                && s.shown.start <= range.start
                && range.end <= s.shown.end
                && (!range.is_empty() || (s.shown.start < range.start && range.end < s.shown.end))
                && !(range == s.shown && inserted.trim().is_empty())
                && !inserted.contains('\n')
        });
        let (raw, close, open) = if !range.is_empty() && range == (0..self.len) {
            (0..self.source.len(), "", "")
        } else if let Some(span) = in_mark {
            let start = span.raw.start + span.delimiter + (range.start - span.shown.start);
            (start..start + range.len(), "", "")
        } else {
            let (left, close) = self.cut(range.start, false);
            let (right, open) = self.cut(range.end, true);
            (left..right, close, open)
        };
        if updated.get(raw.clone()).is_none() {
            return (updated, self.len);
        }
        let cursor = raw.start + close.len() + inserted.len();
        updated.replace_range(raw, &format!("{close}{inserted}{open}"));
        let displayed = Self::project(&updated, None).source_cursor(cursor);
        (updated, displayed)
    }

    fn source_cursor(&self, cursor: usize) -> usize {
        let mut visible = cursor;
        for span in &self.spans {
            if cursor < span.raw.start {
                break;
            }
            if cursor < span.raw.end {
                let offset = cursor.saturating_sub(span.raw.start + span.delimiter);
                return span.shown.start + offset.min(span.shown.len());
            }
            visible = span.shown.end + (cursor - span.raw.end);
        }
        visible
    }
}

fn styled(line: &str, t: Theme) -> StyledText {
    let mut doc = Document::default();
    doc.push_inline(line, 0, false, Some(t));
    StyledText::new(doc.text)
        .with_highlights(doc.highlights)
        .with_font_family_overrides(doc.fonts)
}

pub(super) fn preview(text: &str, t: Theme) -> Div {
    let mut body = div()
        .flex()
        .flex_col()
        .min_w_0()
        .text_size(px(14.))
        .line_height(px(21.));
    let mut gap = 0.;
    for line in text.lines() {
        if line.trim().is_empty() {
            gap = 8.;
            continue;
        }
        let row = div().min_w_0().flex_none().mt(px(gap));
        gap = 0.;
        let row = if let Some(title) = heading(line) {
            gap = 3.;
            row.font_weight(FontWeight::SEMIBOLD)
                .text_color(t.foreground)
                .child(styled(title, t))
        } else if let Some(item) = item(line) {
            gap = 2.;
            row.flex()
                .gap(px(7.))
                .child(div().text_color(t.muted_foreground).child("•"))
                .child(div().flex_1().min_w_0().child(styled(item, t)))
        } else {
            row.child(styled(line, t))
        };
        body = body.child(row);
    }
    body
}

#[test]
fn inline_marks_use_displayed_utf8_byte_ranges_and_preserve_unmatched_markers() {
    let (text, marks) = inline("Pay **€42** with `café**` and **unfinished");
    assert_eq!(text, "Pay €42 with café** and **unfinished");
    assert_eq!(marks[0].1, Mark::Strong);
    assert_eq!(&text[marks[0].0.clone()], "€42");
    assert_eq!(marks[1].1, Mark::Code);
    assert_eq!(&text[marks[1].0.clone()], "café**");
}

#[test]
fn edits_preserve_unselected_markup_and_utf8_offsets() {
    let source = "## Café\n\n+ Pay **€42** with `card`.";
    let mut doc = Document::new(source, Theme::dark());
    let text = std::mem::take(&mut doc.text);
    assert_eq!(text, "Café\n\n•  Pay €42 with card.");
    assert_eq!(&text[doc.highlights[0].0.clone()], "Café");
    assert_eq!(&text[doc.fonts[0].0.clone()], "card");
    let start = text.find('€').unwrap();
    let end = start + "€42".len();
    let (source, pos) = doc.replace(start..end, "£50");
    assert_eq!(source, "## Café\n\n+ Pay **£50** with `card`.");
    assert_eq!(pos, start + "£50".len());
    assert_eq!(
        doc.replace(end..end, "!").0,
        "## Café\n\n+ Pay **€42**! with `card`."
    );
    assert_eq!(
        doc.replace(0..text.len(), "# New\n- **item**"),
        ("# New\n- **item**".into(), "New\n•  item".len())
    );
}

#[test]
fn typing_completes_markup_and_keeps_adjacent_input_outside_it() {
    let mut raw = String::new();
    let mut pos = 0;
    for ch in "# Pay **now**.\n- `café`!".chars() {
        let doc = Document::new(&raw, Theme::light());
        (raw, pos) = doc.replace(pos..pos, &ch.to_string());
    }
    assert_eq!(raw, "# Pay **now**.\n- `café`!");
    assert_eq!(pos, "Pay now.\n•  café!".len());
}

#[test]
fn deletion_across_spans_keeps_delimiters_balanced() {
    let doc = Document::new("Pay **today** or `later`", Theme::light());
    assert_eq!(doc.replace(4..9, "").0, "Pay  or `later`");
    assert_eq!(doc.replace(6..15, "/").0, "Pay **to**/`ter`");
}
