use std::rc::Rc;

use components::{Button, ButtonSize, ButtonVariant, Collapsible, Icon, Theme, UiText};
use gpui::{Context, Div, FontWeight, Hsla, div, prelude::*, px};

use crate::{
    WorkspaceScreen,
    entities::file_name,
    models::plan::{FileDiff, Line},
};

use super::{
    State,
    block::{self, Rows, control},
    column,
};

const PREVIEW_LINES: usize = 14;
const HEADER_HEIGHT: f32 = 33.;

fn addition(t: Theme) -> Hsla {
    let green = t.chart[2];
    Hsla {
        s: (green.s * 2.).min(1.),
        l: if t.dark { green.l } else { green.l * 0.72 },
        ..green
    }
}

pub(super) struct Patch {
    pub path: &'static str,
    lines: Rc<[Line]>,
    rows: Rows,
    digits: usize,
    pub added: usize,
    pub removed: usize,
}

impl Patch {
    pub fn new(file: &FileDiff) -> Self {
        let lines: Rc<[_]> = file.lines().collect();
        Self {
            path: file.path,
            digits: (file.start + lines.len()).to_string().len().max(2),
            added: lines.iter().filter(|line| line.before.is_none()).count(),
            removed: lines.iter().filter(|line| line.after.is_none()).count(),
            lines,
            rows: Rows::default(),
        }
    }
}

pub(super) fn counts(added: usize, removed: usize, t: Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .gap(px(7.))
        .meta_text()
        .font_weight(FontWeight::MEDIUM)
        .when(added > 0, |row| {
            row.child(div().text_color(addition(t)).child(format!("+{added}")))
        })
        .when(removed > 0, |row| {
            row.child(div().text_color(t.destructive).child(format!("−{removed}")))
        })
}

fn row(line: &Line, digits: usize, t: Theme) -> Div {
    let (mark, color) = match (line.before, line.after) {
        (None, _) => ("+", addition(t)),
        (_, None) => ("−", t.destructive),
        _ => ("", t.muted_foreground),
    };
    let number = |value: Option<usize>| {
        div()
            .flex_none()
            .w(px(7. * digits as f32 + 11.))
            .text_right()
            .compact_meta_text()
            .line_height(px(20.))
            .text_color(t.muted_foreground)
            .children(value.map(|n| n.to_string()))
    };
    div()
        .flex()
        .flex_none()
        .min_h(px(20.))
        .pr(px(10.))
        .when(!mark.is_empty(), |s| {
            s.bg(color.opacity(if t.dark { 0.13 } else { 0.09 }))
        })
        .child(
            div()
                .flex()
                .flex_none()
                .pr(px(8.))
                .when(!mark.is_empty(), |s| s.bg(color.opacity(0.09)))
                .child(number(line.before))
                .child(number(line.after)),
        )
        .child(
            div()
                .w(px(23.))
                .flex_none()
                .text_center()
                .text_color(color)
                .child(mark),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .whitespace_normal()
                .child(line.text),
        )
}

pub(super) fn file(
    file: &Patch,
    target: usize,
    state: &State,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Div {
    let path = file.path;
    let open = !state.collapsed.contains(path);
    let name = file_name(path);
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let change = cx.listener(move |g, open: &bool, _, cx| {
        let state = &mut g.session_mut().plan;
        if *open {
            state.collapsed.remove(path);
        } else {
            state.collapsed.insert(path);
            if state.scroll.top_item() == target {
                state.scroll.scroll_to_top_of_item(target);
            }
        }
        cx.notify();
    });
    let (added, removed) = (file.added, file.removed);
    let header = block::header(px(HEADER_HEIGHT), &state.scroll, move |pinned| {
        let trigger = Collapsible::new(path, name, open)
            .on_change(change)
            .render_compact_trigger(t)
            .size_full()
            .aria_label(path)
            .rounded_none()
            .px(px(10.))
            .meta_text()
            .font_weight(FontWeight::MEDIUM)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .font_weight(FontWeight::NORMAL)
                    .text_color(t.muted_foreground)
                    .child(folder),
            )
            .child(counts(added, removed, t));
        div()
            .debug_selector(move || format!("plan-file-{path}"))
            .when(pinned, |s| {
                s.bg(t.muted).border_b_1().border_color(t.border)
            })
            .child(trigger)
    });
    let body = column().relative().pt(px(HEADER_HEIGHT));
    let frame = div()
        .flex()
        .flex_col()
        .flex_none()
        .min_w_0()
        .overflow_hidden()
        .border_1()
        .border_color(t.border)
        .rounded(px(Theme::RADIUS_LG))
        .bg(t.muted);
    if !open {
        return frame.child(body.child(header));
    }
    let lines = file.lines.clone();
    let count = lines.len();
    let digits = file.digits;
    let long = count > PREVIEW_LINES + 3;
    let limited = long && !state.full.contains(path);
    let visible = if limited { PREVIEW_LINES } else { count };
    let code = div()
        .debug_selector(move || format!("plan-diff-{path}"))
        .flex()
        .flex_col()
        .flex_none()
        .border_t_1()
        .border_color(t.border)
        .overflow_hidden()
        .bg(t.background)
        .font_family(if cfg!(target_os = "macos") {
            "Menlo"
        } else {
            "monospace"
        })
        .text_size(px(12.))
        .line_height(px(20.))
        .child(file.rows.render(visible, move |range| {
            column()
                .w_full()
                .debug_selector(move || format!("plan-rows-{path}"))
                .children(range.map(|index| {
                    row(&lines[index], digits, t)
                        .debug_selector(move || format!("plan-line-{path}-{index}"))
                }))
        }));
    frame.child(body.child(code).child(header)).when(long, |s| {
        let (action, label, icon) = if limited {
            (
                "more",
                format!("Show {} more lines", count - visible),
                Icon::ChevronDown,
            )
        } else {
            ("less", "Show fewer lines".into(), Icon::ChevronUp)
        };
        let toggle = cx.listener(move |g, _, _, cx| {
            let state = &mut g.session_mut().plan;
            if limited {
                state.full.insert(path);
            } else {
                state.full.remove(path);
                state.scroll.scroll_to_top_of_item(target);
            }
            cx.notify();
        });
        s.child(
            control(28., move || {
                Button::new((action.into(), path), label)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::ExtraSmall)
                    .icon(icon)
                    .on_click(toggle)
                    .render(t)
                    .rounded_none()
                    .text_color(t.blue())
            })
            .debug_selector(move || format!("plan-{action}-{path}")),
        )
    })
}
