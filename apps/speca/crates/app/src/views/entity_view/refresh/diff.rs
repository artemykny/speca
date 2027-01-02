mod blocks;
pub(super) mod conflicts;
mod source;
pub use source::{source_changes, source_diff};

use super::{Name, WorkspaceScreen, column, line, note, window_layout};
use crate::{
    models::{
        fields::{Field, Kind},
        inspector::{
            Group,
            refresh::{Edit, Phase},
        },
    },
    views::entity_view::{display, markdown},
};
use components::{
    Button, ButtonSize, ButtonVariant, Icon, Theme, Toggle, ToggleGroup, ToggleSize, ToggleVariant,
};
use gpui::{
    App, Context, Div, Entity, FontWeight, HighlightStyle, Role, ScrollHandle, StrikethroughStyle,
    StyledText, Window, combine_highlights, container_query, div, prelude::*, px,
};
use serde_json::Value;
use std::{
    cell::OnceCell,
    collections::{HashMap, HashSet},
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Default)]
pub struct Comparison {
    pub(super) toolbar: Option<Div>,
    pub(super) body: Option<Div>,
    pub(super) side_by_side: bool,
}

impl Comparison {
    pub fn new(mode: Mode, body: Div, t: Theme) -> Self {
        Self {
            toolbar: Some(comparison_toolbar(
                mode_controls(mode, t, |toggle, _| toggle),
                t,
            )),
            body: Some(body),
            side_by_side: mode == Mode::SideBySide,
        }
    }
}

pub(super) enum View<'a> {
    Tab(&'a ScrollHandle),
    Propagation,
}

#[derive(Default)]
struct State {
    proposal: (usize, Option<usize>),
    mode: Mode,
    expanded: HashSet<(Name, usize)>,
    // Each proposal has its own source diff. Reuse its syntax spans in each theme.
    code: [OnceCell<source::Diff>; 2],
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Inline,
    SideBySide,
    Before,
    After,
}

impl Mode {
    pub fn is_diff(self) -> bool {
        matches!(self, Self::Inline | Self::SideBySide)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pane {
    Inline,
    Before,
    After,
}

fn fold_button(
    state: &Entity<State>,
    key: (Name, usize),
    lines: usize,
    t: Theme,
    cx: &App,
) -> (gpui::Stateful<Div>, bool) {
    let state = state.clone();
    let expanded = state.read(cx).expanded.contains(&key);
    let (icon, verb) = if expanded {
        (Icon::ChevronDown, "Hide")
    } else {
        (Icon::ChevronRight, "Show")
    };
    let button = Button::new(
        ("context", key.1),
        format!("{verb} {lines} unchanged lines"),
    )
    .variant(ButtonVariant::Ghost)
    .size(ButtonSize::ExtraSmall)
    .icon(icon)
    .expanded(expanded)
    .on_click(move |_, window, cx| {
        state.update(cx, |state, _| {
            if !state.expanded.remove(&key) {
                state.expanded.insert(key);
            }
        });
        window.refresh();
    })
    .render(t)
    .debug_selector(|| "review-fold".into())
    .text_color(t.muted_foreground)
    .bg(t.muted.opacity(0.65));
    (button, expanded)
}

pub(crate) fn mode_controls(
    active: Mode,
    t: Theme,
    bind: impl Fn(Toggle, Mode) -> Toggle,
) -> gpui::ContainerQuery {
    let toggles = [
        ("Inline", Icon::Rows, Mode::Inline),
        ("Side by side", Icon::Columns, Mode::SideBySide),
        ("Before", Icon::Minus, Mode::Before),
        ("After", Icon::Plus, Mode::After),
    ]
    .map(|(label, icon, mode)| {
        let toggle = Toggle::new(label, label, active == mode);
        let toggle = if mode == active {
            toggle
        } else {
            bind(toggle, mode)
        };
        (toggle, icon)
    });
    container_query(move |size, _, _| {
        let compact = size.width < px(288.);
        let options = toggles.map(|(toggle, icon)| {
            if size.width >= px(372.) {
                toggle.icon(icon)
            } else {
                toggle
            }
        });
        line().child(
            ToggleGroup::new("review-mode", options)
                .size(if compact {
                    ToggleSize::ExtraSmall
                } else {
                    ToggleSize::Small
                })
                .variant(ToggleVariant::Segmented)
                .spacing(if compact { 1. } else { 2. })
                .render(t)
                .aria_label("Review mode")
                .debug_selector(|| "review-mode".into()),
        )
    })
    .flex_1()
    .min_w_0()
    .h(px(Theme::SMALL_CONTROL_HEIGHT))
}

// One row per matching pair keeps the next edit aligned even if just one side wraps.
fn columns(left: impl IntoElement, right: impl IntoElement) -> Div {
    div()
        .flex()
        .min_w_0()
        .gap(px(24.))
        .child(div().id("before").flex_1().min_w_0().child(left))
        .child(div().id("after").flex_1().min_w_0().child(right))
}

fn split_heading(field: Name, t: Theme) -> Div {
    let heading = |label, icon: Icon, tint: gpui::Hsla, selector: Name| {
        line()
            .id(selector)
            .role(Role::Heading)
            .aria_label(format!("{label} · {field}"))
            .debug_selector(move || selector.into())
            .font_weight(FontWeight::MEDIUM)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(18.))
                    .rounded(px(Theme::RADIUS_SM))
                    .bg(tint.opacity(if t.dark { 0.18 } else { 0.11 }))
                    .child(icon.render(13., tint)),
            )
            .child(field)
    };
    columns(
        heading("Before", Icon::Minus, t.destructive, "review-before"),
        heading("After", Icon::Plus, t.chart[2], "review-after"),
    )
}

fn state(
    g: &WorkspaceScreen,
    name: Name,
    proposal: (usize, Option<usize>),
    cx: &mut Context<WorkspaceScreen>,
) -> Entity<State> {
    let state = g
        .session()
        .editor
        .update(cx, |editor, cx| editor.view_state::<State>(name, cx));
    if state.read(cx).proposal != proposal {
        state.update(cx, |s, _| {
            *s = State {
                proposal,
                mode: s.mode,
                ..State::default()
            }
        });
    }
    state
}

pub(crate) fn open_diff(g: &WorkspaceScreen, name: Name, cx: &mut Context<WorkspaceScreen>) {
    let attempt = g.session().inspector.update(cx, |model, _| {
        let r = model.refreshes.get_mut(name).unwrap();
        r.selected_revision = None;
        r.request.attempt
    });
    state(g, name, (attempt, None), cx).update(cx, |s, _| s.mode = g.session().propagation_mode);
    window_layout::open_review(g, name, cx);
}

pub(super) fn render(
    g: &WorkspaceScreen,
    name: Name,
    view: View<'_>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Comparison {
    let t = g.theme;
    let r = &g.session().inspector.read(cx).refreshes[name];
    let revision = match view {
        View::Tab(_) => r.selected_revision,
        View::Propagation => None,
    };
    let attempt = r.request.attempt;
    let state = state(g, name, (attempt, revision), cx);
    let mode = match view {
        View::Tab(_) => state.read(cx).mode,
        View::Propagation => g.session().propagation_mode,
    };
    let side_by_side = mode == Mode::SideBySide;
    let model = g.session().inspector.read(cx);
    let r = &model.refreshes[name];
    let report = revision.map_or(&r.report, |i| &r.revisions[i].report);
    let toolbar = || {
        let View::Tab(scroll) = view else {
            return None;
        };
        let selector = mode_controls(mode, t, |toggle, next| {
            let scroll = scroll.clone();
            let state = state.clone();
            toggle.on_click(cx.listener(move |_, _, _, cx| {
                if !mode.is_diff() || !next.is_diff() {
                    scroll.set_offset(Default::default());
                }
                state.update(cx, |state, _| state.mode = next);
                cx.notify();
            }))
        });
        Some(comparison_toolbar(selector, t))
    };
    if revision.is_none()
        && !r.conflicts.is_empty()
        && matches!(r.phase, Phase::Conflict | Phase::Approved)
    {
        return Comparison {
            toolbar: toolbar(),
            body: Some(conflicts::render(g, name, mode, window, cx)),
            side_by_side,
        };
    }
    if report.package().is_some()
        && let Some(render) = model
            .catalog()
            .custom_entity(name)
            .and_then(|ty| ty.review_package)
    {
        let toolbar = toolbar();
        let body = window.with_element_namespace(("package", attempt), |window| {
            render(g, name, revision, mode, window, cx)
        });
        return Comparison {
            toolbar,
            body: Some(body),
            side_by_side,
        };
    }
    if let (Some(view), Some(before), Some(after)) = (
        model.catalog().source_view(name),
        r.request.source.as_ref(),
        report.source(),
    ) {
        let diff = state.read(cx).code[usize::from(t.dark)].get_or_init(|| {
            source::Diff::new(view.highlight, before, after, before.first_line, false, t)
        });
        return Comparison {
            toolbar: toolbar(),
            body: Some(diff.render(&state, mode, t, cx)),
            side_by_side,
        };
    }
    let edits: Vec<_> = report
        .edits
        .iter()
        .filter_map(|edit| match edit {
            Edit::Content(field, value) => Some((*field, value)),
            _ => None,
        })
        .collect();
    if edits.is_empty() {
        let message = if report.edits.is_empty() {
            "No edits needed"
        } else {
            "No content edits"
        };
        return Comparison {
            body: (revision.is_some() || matches!(r.phase, Phase::Review | Phase::Approved))
                .then(|| no_edits(message, t)),
            ..Default::default()
        };
    }
    let fields = model.catalog().schema(model.catalog().kind(name)).fields;
    Comparison {
        toolbar: toolbar(),
        body: Some(content_diff(
            fields,
            &r.request.content,
            &edits,
            &state,
            mode,
            t,
            cx,
        )),
        side_by_side,
    }
}

fn comparison_toolbar(selector: impl IntoElement, t: Theme) -> Div {
    line()
        .pb(px(8.))
        .border_b_1()
        .border_color(t.border)
        .child(selector)
}

fn no_edits(message: Name, t: Theme) -> Div {
    column().child(
        note("no-edits", Icon::FileText, t.muted_foreground, message)
            .debug_selector(|| "refresh-no-edits".into())
            .font_weight(FontWeight::MEDIUM),
    )
}

#[derive(Clone, Copy)]
pub struct FieldChange<'a> {
    pub field: Name,
    pub kind: Kind,
    pub before: &'a Value,
    pub after: &'a Value,
}

pub fn proposed_edits(
    changes: &[FieldChange<'_>],
    mode: Mode,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    if changes.is_empty() {
        return no_edits("No edits needed", t);
    }
    let state = window.use_keyed_state("field-comparison", cx, |_, _| State::default());
    changes_view(changes.iter().copied(), &state, mode, t, cx)
}

fn content_diff(
    fields: &[Field],
    original: &HashMap<Name, Value>,
    edits: &[(Name, &Value)],
    state: &Entity<State>,
    mode: Mode,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Div {
    if mode.is_diff() {
        let changes = edits.iter().map(|&(field, after)| {
            let kind = fields
                .iter()
                .find(|f| f.group == Group::Content && f.name == field)
                .map_or(Kind::Text, |f| f.kind);
            let before = original.get(field).unwrap_or(&Value::Null);
            FieldChange {
                field,
                kind,
                before,
                after,
            }
        });
        changes_view(changes, state, mode, t, cx)
    } else {
        let changes = fields
            .iter()
            .filter(|f| f.group == Group::Content)
            .map(|field| {
                let before = original.get(field.name).unwrap_or(&Value::Null);
                let after = edits
                    .iter()
                    .find_map(|&(key, value)| (key == field.name).then_some(value))
                    .unwrap_or(before);
                FieldChange {
                    field: field.name,
                    kind: field.kind,
                    before,
                    after,
                }
            });
        changes_view(changes, state, mode, t, cx)
    }
}

fn changes_view<'a>(
    changes: impl IntoIterator<Item = FieldChange<'a>>,
    state: &Entity<State>,
    mode: Mode,
    t: Theme,
    cx: &App,
) -> Div {
    let mut body = column();
    let side_by_side = mode == Mode::SideBySide;
    for (
        index,
        FieldChange {
            field,
            kind,
            before,
            after,
        },
    ) in changes.into_iter().enumerate()
    {
        if mode.is_diff() {
            let row = field_row(field, kind, side_by_side, t)
                .id(("edit", index))
                .role(Role::Group)
                .aria_label(field)
                .debug_selector(move || format!("refresh-diff-{field}"));
            let row = components::selection::field(field, || {
                if matches!(kind, Kind::Markdown)
                    && let (Some(old), Some(new)) = (before.as_str(), after.as_str())
                {
                    row.child(blocks::render(field, old, new, state, mode, t, cx))
                } else {
                    let left = value_change(kind, before, false, t);
                    let right = value_change(kind, after, true, t);
                    row.child(if side_by_side {
                        columns(left, right)
                    } else {
                        line()
                            .flex_wrap()
                            .gap(px(10.))
                            .child(left)
                            .child(Icon::ArrowRight.render(14., t.muted_foreground))
                            .child(right)
                    })
                }
            });
            body = body.child(row);
        } else {
            let label = field;
            let value = if mode == Mode::After { after } else { before };
            let row = field_row(label, kind, false, t)
                .id(label)
                .debug_selector(move || format!("review-preview-{label}"));
            let row = components::selection::field(label, || {
                if matches!(kind, Kind::Markdown)
                    && let Some(text) = value.as_str()
                {
                    row.role(Role::Group)
                        .aria_label(label)
                        .child(blocks::render(label, text, text, state, mode, t, cx))
                } else {
                    row.role(Role::Label)
                        .aria_label(format!("{label} · {}", readable(kind, value)))
                        .child(display::preview(kind, value, t).min_w_0())
                }
            });
            body = body.child(row);
        }
    }
    body
}

fn field_row(field: Name, kind: Kind, side_by_side: bool, t: Theme) -> Div {
    let heading = if side_by_side && kind.is_block() {
        split_heading(field, t)
    } else {
        div()
            .font_weight(FontWeight::MEDIUM)
            .child(components::selection::text(field))
    };
    let row = div()
        .flex()
        .min_w_0()
        .gap(px(8.))
        .py(px(14.))
        .border_b_1()
        .border_color(t.border.opacity(0.7))
        .child(heading);
    if kind.is_block() || side_by_side {
        row.flex_col()
    } else {
        row.flex_wrap().items_center().justify_between()
    }
}

fn readable(kind: Kind, value: &Value) -> String {
    match value {
        Value::String(text) if matches!(kind, Kind::Markdown) => markdown::plain_text(text),
        Value::String(text) => text.clone(),
        Value::Bool(yes) => if *yes { "Yes" } else { "No" }.into(),
        Value::Null => "Empty".into(),
        _ => value.to_string(),
    }
}

fn value_change(kind: Kind, value: &Value, added: bool, t: Theme) -> Div {
    let (label, icon, tint) = if added {
        ("After", Icon::Plus, t.chart[2])
    } else {
        ("Before", Icon::Minus, t.destructive)
    };
    line()
        .gap(px(5.))
        .rounded(px(Theme::RADIUS_MD))
        .px(px(7.))
        .py(px(2.))
        .bg(tint.opacity(if added { 0.16 } else { 0.09 }))
        .child(icon.render(12., tint))
        .child(
            div()
                .id(label)
                .role(Role::Label)
                .aria_label(format!("{label} · {}", readable(kind, value)))
                .min_w_0()
                .child(display::preview(kind, value, t)),
        )
}

// Keep shared words and punctuation outside the highlighted replacement.
fn common_edges<'a>(
    a: impl DoubleEndedIterator<Item = &'a str>,
    b: impl DoubleEndedIterator<Item = &'a str>,
) -> (usize, usize) {
    let mut start = 0;
    let mut a = a.peekable();
    let mut b = b.peekable();
    while a.peek().is_some() && a.peek() == b.peek() {
        start += a.next().unwrap().len();
        b.next();
    }
    let end = a
        .rev()
        .zip(b.rev())
        .take_while(|(a, b)| a == b)
        .map(|(s, _)| s.len())
        .sum();
    (start, end)
}

fn words(old: &str, new: &str, pane: Pane, t: Theme) -> Div {
    let (source, other, label, tint) = match pane {
        Pane::Before => (old, new, "Before", t.destructive.opacity(0.14)),
        Pane::After => (new, old, "After", t.chart[2].opacity(0.24)),
        Pane::Inline => return inline_words(old, new, t),
    };
    if source.is_empty() {
        return div();
    }
    let doc = markdown::Document::new(source, t);
    let other = markdown::plain_text(other);
    let range = if doc.text == other {
        // A formatting-only change can have the same visible text.
        0..doc.text.len()
    } else {
        let (start, end) = common_edges(doc.text.split_word_bounds(), other.split_word_bounds());
        start..doc.text.len() - end
    };
    let description = format!("{label} · {}", doc.text);
    let style = HighlightStyle {
        background_color: Some(tint),
        ..Default::default()
    };
    marked(doc, description, [(range, style)])
}

fn inline_words(old: &str, new: &str, t: Theme) -> Div {
    let before = markdown::plain_text(old);
    let mut after = markdown::Document::new(new, t);
    let (start, end) = common_edges(before.split_word_bounds(), after.text.split_word_bounds());
    let removed = &before[start..before.len() - end];
    let added = &after.text[start..after.text.len() - end];
    if removed.is_empty() && added.is_empty() {
        return column()
            .gap(px(4.))
            .when(!old.is_empty(), |s| {
                s.child(value_change(Kind::Markdown, &Value::from(old), false, t))
            })
            .when(!new.is_empty(), |s| {
                s.child(value_change(Kind::Markdown, &Value::from(new), true, t))
            });
    }
    let description = format!("Before · {before}\nAfter · {}", after.text);
    let added_len = added.len();
    let gap = if removed.is_empty() || added.is_empty() {
        ""
    } else {
        " "
    };
    let inserted = removed.len() + gap.len();
    after.text.insert_str(start, &format!("{removed}{gap}"));
    for range in after
        .highlights
        .iter_mut()
        .map(|(range, _)| range)
        .chain(after.fonts.iter_mut().map(|(range, _)| range))
    {
        if range.start >= start {
            range.start += inserted;
        }
        if range.end > start {
            range.end += inserted;
        }
    }
    let marks = [
        (
            start..start + removed.len(),
            HighlightStyle {
                background_color: Some(t.destructive.opacity(0.11)),
                strikethrough: Some(StrikethroughStyle {
                    thickness: px(1.),
                    color: Some(t.destructive),
                }),
                ..Default::default()
            },
        ),
        (
            start + inserted..start + inserted + added_len,
            HighlightStyle {
                background_color: Some(t.chart[2].opacity(0.24)),
                font_weight: Some(FontWeight::MEDIUM),
                ..Default::default()
            },
        ),
    ];
    marked(after, description, marks)
}

fn marked(
    doc: markdown::Document,
    description: String,
    marks: impl IntoIterator<Item = (std::ops::Range<usize>, HighlightStyle)>,
) -> Div {
    div().child(
        div()
            .id("word-changes")
            .role(Role::Label)
            .aria_label(description)
            .debug_selector(|| "review-word-changes".into())
            .text_size(px(14.))
            .line_height(px(23.))
            .child(components::selection::styled(
                StyledText::new(doc.text)
                    .with_highlights(combine_highlights(doc.highlights, marks))
                    .with_font_family_overrides(doc.fonts),
            )),
    )
}
