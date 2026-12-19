use std::ops::Range;

use components::Theme;
use gpui::{Div, FontWeight, HighlightStyle, StyledText, div, prelude::*, px};

#[derive(Debug, PartialEq)]
enum Mark {
    Strong,
    Code,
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

fn styled(line: &str, t: Theme) -> StyledText {
    let (text, marks) = inline(line);
    let mono = if cfg!(target_os = "macos") {
        "Menlo"
    } else {
        "monospace"
    };
    let mut fonts = Vec::new();
    let highlights = marks.into_iter().map(|(range, mark)| {
        let mut style = HighlightStyle::default();
        match mark {
            Mark::Strong => style.font_weight = Some(FontWeight::SEMIBOLD),
            Mark::Code => {
                style.color = Some(t.foreground);
                fonts.push((range.clone(), mono.into()));
            }
        }
        (range, style)
    });
    StyledText::new(text)
        .with_highlights(highlights)
        .with_font_family_overrides(fonts)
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
        let title = line.trim_start_matches('#');
        let level = line.len() - title.len();
        let row = if (1..=6).contains(&level) && title.starts_with(' ') {
            gap = 3.;
            row.font_weight(FontWeight::SEMIBOLD)
                .text_color(t.foreground)
                .child(styled(title.trim_start(), t))
        } else if let Some(item) = line
            .strip_prefix(['-', '*', '+'])
            .and_then(|rest| rest.strip_prefix(' '))
        {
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
