//! Source presentation shared by file views and inline declarations.
pub mod outline;

use crate::entities::file_name;
use components::{Button, ButtonSize, Icon, Orientation, ScrollArea, Theme, UiText};
use gpui::{
    AnyElement, App, Div, FontWeight, HighlightStyle, Role, SharedString, Stateful, StyledText,
    Window, div, prelude::*, px,
};
use std::ops::Range;

pub const HEIGHT: f32 = 21.;
pub const GUTTER: f32 = 50.;
pub const FONT: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "monospace"
};

fn column() -> Div {
    div().flex().flex_col().min_w_0().flex_none()
}

pub fn document(heading: Div) -> Div {
    column().gap(px(14.)).child(heading)
}

pub fn heading(title: impl Into<SharedString>, kind: &'static str, icon: Icon, t: Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(icon.render(18., t.blue()))
        .child(
            div()
                .heading_text()
                .font_weight(FontWeight::SEMIBOLD)
                .child(components::selection::text(title)),
        )
        .child(div().meta_text().text_color(t.muted_foreground).child(kind))
}

pub fn actions(
    buttons: impl IntoIterator<Item = (&'static str, Button)>,
    copy: Option<String>,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    div()
        .ml_auto()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .debug_selector(|| "go-actions".into())
        .children(buttons.into_iter().map(|(op, button)| {
            button
                .size(ButtonSize::ExtraSmall)
                .render(t)
                .debug_selector(move || format!("go-operation-{op}"))
        }))
        .when_some(copy, |bar, text| {
            bar.child(
                Button::copy("copy-go", "Copy source", text, window, cx)
                    .render(t)
                    .debug_selector(|| "go-copy".into()),
            )
        })
}

pub fn syntax_style(scope: &str, t: Theme) -> Option<HighlightStyle> {
    let color = match scope {
        "keyword" => t.chart[3],
        "string" => t.chart[2],
        "type" | "function" | "function.builtin" | "function.method" => t.blue(),
        "number" | "constant.builtin" => t.chart[4],
        "comment" => t.muted_foreground,
        _ => return None,
    };
    Some(HighlightStyle {
        color: Some(color),
        ..Default::default()
    })
}

pub fn fragment(
    text: &str,
    highlights: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
) -> AnyElement {
    components::selection::styled(StyledText::new(text.to_owned()).with_highlights(highlights))
}

pub fn line() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .whitespace_nowrap()
        .font_family(FONT)
        .text_size(px(13.))
        .line_height(px(HEIGHT))
}

pub fn fold_marker(line: &str, t: Theme) -> Div {
    let closing = if line.trim_end().ends_with('(') {
        " … )"
    } else {
        " … }"
    };
    div().text_color(t.muted_foreground).child(closing)
}

pub fn fold_button(index: usize, closed: bool, t: Theme) -> Stateful<Div> {
    let icon = if closed {
        Icon::ChevronRight
    } else {
        Icon::ChevronDown
    };
    let action = if closed { "Expand" } else { "Fold" };
    div()
        .id(("fold", index))
        .role(Role::Button)
        .aria_label(format!("{action} line {}", index + 1))
        .aria_expanded(!closed)
        .debug_selector(move || format!("go-fold-{}", index + 1))
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .size(px(18.))
        .rounded(px(4.))
        .hover(|s| s.bg(t.accent))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
        .child(icon.render(12., t.muted_foreground))
}

pub fn number(index: usize, t: Theme) -> Div {
    div()
        .w(px(27.))
        .pr(px(6.))
        .text_right()
        .flex_none()
        .meta_text()
        .font_family(FONT)
        .text_color(t.muted_foreground)
        .child((index + 1).to_string())
}

pub fn row(t: Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .min_w_full()
        .h(px(HEIGHT))
        .items_center()
        .hover(|s| s.bg(t.muted.opacity(0.65)))
}

/// A multiline field occupies several numbered lines but a single fold control.
pub fn numbered_row(index: usize, lines: usize, fold: Option<Stateful<Div>>, t: Theme) -> Div {
    row(t)
        .h(px(HEIGHT * lines as f32))
        .child(column().children(
            (index..index + lines).map(|i| number(i, t).h(px(HEIGHT)).line_height(px(HEIGHT))),
        ))
        .child(div().w(px(23.)).flex_none().children(fold))
}

pub fn listing(
    path: &'static str,
    rows: Vec<Div>,
    snippet: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let body = column()
        .id("structured-go")
        .debug_selector(|| "structured-go".into())
        .w_full()
        .items_start()
        .children(rows)
        .restrict_scroll_to_axis();
    if !snippet {
        return body
            .border_t_1()
            .border_color(t.border)
            .py(px(12.))
            .overflow_x_scroll();
    }
    let handle = window
        .use_keyed_state("snippet-scroll", cx, |_, _| gpui::ScrollHandle::new())
        .read(cx)
        .clone();
    ScrollArea::new("snippet", &handle)
        .orientation(Orientation::Horizontal)
        .auto_hide(true)
        .render_with_viewport(body.pb(px(10.)), t, window, cx)
        .tab_stop(handle.max_offset().x > px(0.))
        .aria_label(format!("Source of {}", file_name(path)))
        .w_full()
        .flex_none()
}
