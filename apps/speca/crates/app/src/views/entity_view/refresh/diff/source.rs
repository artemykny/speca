use super::{Mode, Name, State, WorkspaceScreen, column, common_edges, fold_button, line};
use crate::entities::{SourceHighlighter, SourceSnapshot, SourceView};
use components::{Icon, Theme, UiText};
use gpui::{
    App, Context, Div, Entity, FontWeight, HighlightStyle, Role, SharedString, StyledText, Window,
    combine_highlights, div, prelude::*, px,
};
use similar::{Algorithm, DiffOp, DiffTag, capture_diff_slices};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

const FONT: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "monospace"
};

/// Render one declaration inside a custom package view. The caller scopes
/// window state to the declaration and its detail level.
pub fn source_diff(
    view: &SourceView,
    mode: Mode,
    before: &SourceSnapshot,
    after: &SourceSnapshot,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let state = window.use_keyed_state("source-comparison", cx, |_, _| State::default());
    let diff = state.read(cx).code[usize::from(t.dark)].get_or_init(|| {
        Diff::new(
            view.highlight,
            before,
            &after.text,
            after.first_line,
            true,
            t,
        )
    });
    diff.render(&state, mode, t, cx)
}

pub fn source_changes(
    highlight: SourceHighlighter,
    mode: Mode,
    before: &SourceSnapshot,
    after: &SourceSnapshot,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let state = window.use_keyed_state("source-comparison", cx, |_, _| State::default());
    let diff = Diff::new(highlight, before, &after.text, after.first_line, false, t);
    diff.render(&state, mode, t, cx)
}

struct Line {
    number: usize,
    text: SharedString,
    syntax: Vec<(Range<usize>, HighlightStyle)>,
    changed: Vec<Range<usize>>,
}

// A signature can lose a parameter and gain a result on the same line.
// Keep the tokens in between unmarked, including the original return type.
fn mark_changes(before: &mut Line, after: &mut Line) {
    let old = before.text.split_word_bounds();
    let new = after.text.split_word_bounds();
    if before.text.len().max(after.text.len()) > 4096 {
        let (prefix, suffix) = common_edges(old, new);
        before.changed.push(prefix..before.text.len() - suffix);
        after.changed.push(prefix..after.text.len() - suffix);
        return;
    }
    let a: Vec<_> = old.collect();
    let b: Vec<_> = new.collect();
    let mut left = 0;
    let mut right = 0;
    for op in capture_diff_slices(Algorithm::Myers, &a, &b) {
        let old_len = a[op.old_range()].iter().map(|s| s.len()).sum::<usize>();
        let new_len = b[op.new_range()].iter().map(|s| s.len()).sum::<usize>();
        if op.tag() != DiffTag::Equal {
            if old_len > 0 {
                before.changed.push(left..left + old_len);
            }
            if new_len > 0 {
                after.changed.push(right..right + new_len);
            }
        }
        left += old_len;
        right += new_len;
    }
}

// Highlight the complete revision first so multiline strings and comments retain their scope.
fn lines(highlight: SourceHighlighter, source: &str, first: usize, t: Theme) -> Vec<Line> {
    let text = source.replace('\t', "    ");
    let styles = highlight(&text, t);
    let mut offset = 0;
    text.split_inclusive('\n')
        .enumerate()
        .map(|(index, raw)| {
            let start = offset;
            offset += raw.len();
            let code = raw.trim_end_matches(['\r', '\n']);
            let end = start + code.len();
            let syntax = styles[styles.partition_point(|(range, _)| range.end <= start)..]
                .iter()
                .take_while(|(range, _)| range.start < end)
                .map(|(range, style)| {
                    (
                        range.start.saturating_sub(start)..range.end.min(end) - start,
                        *style,
                    )
                })
                .collect();
            Line {
                number: first + index,
                text: code.to_owned().into(),
                syntax,
                changed: Vec::new(),
            }
        })
        .collect()
}

pub(super) struct Diff {
    file: Name,
    before: Vec<Line>,
    after: Vec<Line>,
    ops: Vec<DiffOp>,
    added: usize,
    removed: usize,
    gutter: f32,
    embedded: bool,
}

impl Diff {
    pub(super) fn new(
        highlight: SourceHighlighter,
        original: &SourceSnapshot,
        updated: &str,
        first_after: usize,
        embedded: bool,
        t: Theme,
    ) -> Self {
        let old: Vec<_> = original.text.split_inclusive('\n').collect();
        let new: Vec<_> = updated.split_inclusive('\n').collect();
        let ops = capture_diff_slices(Algorithm::Patience, &old, &new);
        let mut before = lines(highlight, &original.text, original.first_line, t);
        let mut after = lines(highlight, updated, first_after, t);
        let (mut added, mut removed) = (0, 0);
        for op in &ops {
            if op.tag() == DiffTag::Equal {
                continue;
            }
            added += op.new_range().len();
            removed += op.old_range().len();
            for (a, b) in op.old_range().zip(op.new_range()) {
                mark_changes(&mut before[a], &mut after[b]);
            }
        }
        let last = (original.first_line + before.len())
            .max(first_after + after.len())
            .saturating_sub(1);
        let gutter = 12. + last.to_string().len().max(2) as f32 * 7.5;
        Self {
            file: original.file,
            before,
            after,
            ops,
            added,
            removed,
            gutter,
            embedded,
        }
    }

    fn header(&self, mode: Mode, t: Theme) -> Div {
        let path = self.file;
        let header = line()
            .px(px(12.))
            .py(px(9.))
            .bg(t.muted)
            .border_b_1()
            .border_color(t.border)
            .meta_text()
            .child(Icon::File.render(15., t.muted_foreground))
            .child(
                div()
                    .id("path")
                    .role(Role::Label)
                    .aria_label(path)
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .child(path),
            );
        if mode.is_diff() {
            header.child(
                line()
                    .id("counts")
                    .role(Role::Label)
                    .aria_label(format!(
                        "{} lines added, {} removed",
                        self.added, self.removed
                    ))
                    .debug_selector(|| "source-diff-counts".into())
                    .flex_none()
                    .gap(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(
                        div()
                            .text_color(t.chart[2])
                            .child(format!("+{}", self.added)),
                    )
                    .child(
                        div()
                            .text_color(t.destructive)
                            .child(format!("−{}", self.removed)),
                    ),
            )
        } else {
            let count = if mode == Mode::Before {
                self.before.len()
            } else {
                self.after.len()
            };
            header.child(
                div()
                    .flex_none()
                    .text_color(t.muted_foreground)
                    .child(format!("{count} lines")),
            )
        }
    }

    pub(super) fn render(&self, state: &Entity<State>, mode: Mode, t: Theme, cx: &App) -> Div {
        let mut body = column()
            .when(!self.embedded, |s| {
                s.mt(px(12.))
                    .rounded(px(Theme::RADIUS_LG))
                    .border_1()
                    .border_color(t.border)
            })
            .overflow_hidden()
            .debug_selector(|| "source-diff".into())
            .when(!self.embedded, |s| s.child(self.header(mode, t)));
        if !mode.is_diff() {
            let (label, lines) = if mode == Mode::Before {
                ("before", &self.before)
            } else {
                ("after", &self.after)
            };
            return body.children(
                lines
                    .iter()
                    .map(|line| self.cell(label, line, &[Some(line.number)], false, t)),
            );
        }
        for op in &self.ops {
            let old = op.old_range();
            let new = op.new_range();
            if op.tag() == DiffTag::Equal {
                // Retain three lines next to each change, including at the edges of a file.
                let start = if old.start == 0 { 0 } else { 3 };
                let end =
                    old.len()
                        .saturating_sub(if old.end == self.before.len() { 0 } else { 3 });
                let pair = |i| self.row(mode, Some(old.start + i), Some(new.start + i), false, t);
                if end > start + 5 && self.before.len().max(self.after.len()) > 35 {
                    let offset = old.start;
                    let (button, expanded) =
                        fold_button(state, (self.file, old.start), end - start, t, cx);
                    body = body.children((0..start).map(pair)).child(
                        button
                            .rounded_none()
                            .debug_selector(move || format!("source-fold-{offset}")),
                    );
                    if expanded {
                        body = body.children((start..end).map(pair));
                    }
                    body = body.children((end..old.len()).map(pair));
                } else {
                    body = body.children((0..old.len()).map(pair));
                }
            } else if mode == Mode::SideBySide {
                body = body.children((0..old.len().max(new.len())).map(|i| {
                    let a = (i < old.len()).then_some(old.start + i);
                    let b = (i < new.len()).then_some(new.start + i);
                    self.row(mode, a, b, true, t)
                }));
            } else {
                body = body
                    .children(old.map(|i| self.row(mode, Some(i), None, true, t)))
                    .children(new.map(|i| self.row(mode, None, Some(i), true, t)));
            }
        }
        body
    }

    fn row(
        &self,
        mode: Mode,
        old: Option<usize>,
        new: Option<usize>,
        changed: bool,
        t: Theme,
    ) -> Div {
        let left = old.map(|i| &self.before[i]);
        let right = new.map(|i| &self.after[i]);
        if mode == Mode::SideBySide {
            let pane = |label, line: Option<&Line>| {
                let cell = line.map_or_else(
                    || div().bg(t.muted),
                    |line| self.cell(label, line, &[Some(line.number)], changed, t),
                );
                cell.flex_1().min_w_0()
            };
            div()
                .flex()
                .flex_none()
                .min_w_0()
                .child(pane("before", left))
                .child(div().w_px().flex_none().bg(t.border))
                .child(pane("after", right))
        } else if self.embedded {
            // Keep the same single gutter as a collapsed package signature.
            let line = right.or(left).unwrap();
            let side = if right.is_some() { "after" } else { "before" };
            self.cell(side, line, &[Some(line.number)], changed, t)
        } else {
            let numbers = [left.map(|l| l.number), right.map(|l| l.number)];
            if let Some(line) = right {
                self.cell("after", line, &numbers, changed, t)
            } else {
                self.cell("before", left.unwrap(), &numbers, changed, t)
            }
        }
    }

    fn cell(
        &self,
        side: Name,
        line: &Line,
        numbers: &[Option<usize>],
        changed: bool,
        t: Theme,
    ) -> Div {
        let (mark, tint) = if side == "before" {
            ("−", t.destructive)
        } else {
            ("+", t.chart[2])
        };
        let highlights = line
            .changed
            .iter()
            .filter(|r| changed && !r.is_empty())
            .map(|range| {
                (
                    range.clone(),
                    HighlightStyle {
                        background_color: Some(tint.opacity(0.23)),
                        ..Default::default()
                    },
                )
            });
        let text = StyledText::new(line.text.clone())
            .with_highlights(combine_highlights(line.syntax.clone(), highlights));
        let number = line.number;
        let sign = if changed { mark } else { "" };
        // The first row of a changed signature also has the body disclosure.
        let revision = if side == "before" {
            &self.before
        } else {
            &self.after
        };
        let signed_number = self.embedded
            && changed
            && revision.first().is_some_and(|first| first.number == number);
        div()
            .flex()
            .flex_none()
            .min_w_0()
            .min_h(px(21.))
            .font_family(FONT)
            .text_size(px(if self.embedded { 13. } else { 12. }))
            .line_height(px(21.))
            .when(changed, |s| {
                s.bg(tint.opacity(if t.dark { 0.13 } else { 0.09 }))
            })
            .children(numbers.iter().map(|number| {
                div()
                    .flex_none()
                    .w(px(self.gutter))
                    .text_right()
                    .pr(px(if signed_number { 3. } else { 6. }))
                    .text_color(if signed_number {
                        tint
                    } else {
                        t.muted_foreground
                    })
                    .text_size(px(if self.embedded && !signed_number {
                        12.
                    } else {
                        11.
                    }))
                    .child(number.map_or_else(String::new, |n| {
                        if signed_number {
                            format!("{sign}{n}")
                        } else {
                            n.to_string()
                        }
                    }))
            }))
            .child(
                div()
                    .flex_none()
                    .w(px(if self.embedded { 23. } else { 18. }))
                    .text_center()
                    .text_color(tint)
                    .child(if signed_number { "" } else { sign }),
            )
            .child(
                div()
                    .id((side, number))
                    .role(Role::Label)
                    .aria_label(format!("{side} {number} {sign} {}", line.text))
                    .debug_selector(move || format!("source-{side}-{number}"))
                    .min_w_0()
                    .flex_1()
                    .pr(px(8.))
                    .whitespace_normal()
                    .child(components::selection::field(
                        format!("{} · {number}", self.file),
                        || components::selection::styled(text),
                    )),
            )
    }
}
