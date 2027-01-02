use super::{Draft, Field, Group, Kind, column, inputs::Editor, markdown};
use crate::WorkspaceScreen;
use components::{Button, ButtonSize, ButtonVariant, FieldSet, Icon, Label, Theme, Tooltip};
use gpui::{
    AnyElement, App, Context, Div, ScrollHandle, SharedString, Stateful, Window, div, prelude::*,
    px, relative,
};
use serde_json::Value;

pub(super) fn group(
    entity: &'static str,
    group: Group,
    fields: &[(Field, Option<Value>)],
    editable: bool,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<Stateful<Div>> {
    let mut rows = Vec::new();
    for (field, value) in fields.iter().filter(|(field, _)| field.group == group) {
        let draft = editable.then(|| Draft::load(g, entity, *field, cx));
        let problem = draft
            .as_ref()
            .and_then(|draft| draft.result(&g.sidebar.catalog).err())
            .or_else(|| {
                field
                    .problem(value.as_ref(), &g.sidebar.catalog)
                    .map(str::to_owned)
            });
        let highlight = g
            .session()
            .editor
            .read(cx)
            .highlight
            .as_ref()
            .filter(|h| h.group == group && h.entity == entity && h.field == field.name);
        let content = match draft {
            Some(draft) => Content::Editor(draft.editor(&g.sidebar.catalog, cx)),
            None => Content::ReadOnly(value.clone().unwrap_or_default()),
        };
        rows.push(FieldRow {
            field: *field,
            content,
            control: None,
            problem,
            highlighted: highlight.is_some(),
            reveal: highlight.and_then(|h| Some((h.reveal.take()?, h.bottom_inset))),
        });
    }
    (!rows.is_empty()).then(|| field_group(group, rows, g.theme, window, cx))
}

enum Content {
    Editor(Editor),
    ReadOnly(Value),
}

/// The group owns labels, optional controls and validation. Each row supplies its value view.
pub struct FieldRow {
    field: Field,
    content: Content,
    control: Option<AnyElement>,
    problem: Option<String>,
    highlighted: bool,
    reveal: Option<(ScrollHandle, f32)>,
}

impl FieldRow {
    fn new(field: Field, content: Content) -> Self {
        Self {
            field,
            content,
            control: None,
            problem: None,
            highlighted: false,
            reveal: None,
        }
    }

    pub fn editor(field: Field, value: impl Into<Value>) -> Self {
        Self::new(field, Content::Editor(Editor::new(field, &value.into())))
    }

    pub fn read_only(field: Field, value: impl Into<Value>) -> Self {
        Self::new(field, Content::ReadOnly(value.into()))
    }

    /// Replace the value control while keeping the label, optional action and error.
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }

    pub fn references(mut self, names: impl IntoIterator<Item = &'static str>) -> Self {
        if let Content::Editor(editor) = &mut self.content {
            editor.references = names
                .into_iter()
                .map(|name| (name, SharedString::from(name)))
                .collect();
        }
        self
    }

    pub fn error(mut self, problem: impl Into<String>) -> Self {
        self.problem = Some(problem.into());
        self
    }

    fn render(self, first: bool, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let field = self.field;
        let name = field.name;
        let lead = field.group == Group::Content
            && first
            && !field.optional
            && matches!(field.kind, Kind::Markdown);
        let row = column()
            .when(self.highlighted, |s| {
                s.mx(px(-6.))
                    .px(px(6.))
                    .rounded(px(Theme::RADIUS_MD))
                    .bg(t.selection_fill())
                    .when_some(self.reveal, |s, (scroll, inset)| {
                        super::reveal_row(s, scroll, inset)
                    })
            })
            .id(name)
            .group("property")
            .debug_selector(|| {
                if self.highlighted {
                    format!("highlight-field-{name}")
                } else {
                    format!("field-{name}")
                }
            })
            .gap(px(4.));
        let row = match self.content {
            Content::Editor(editor) => editor_row(row, &editor, self.control, lead, t, window, cx),
            Content::ReadOnly(value) => {
                let input = self
                    .control
                    .unwrap_or_else(|| preview(field.kind, &value, t).into_any_element());
                field_row(row, field, lead, input, None, t)
            }
        };
        row.when_some(self.problem, |s, error| {
            s.child(
                components::Field::error_message(error, t).debug_selector(|| "field-error".into()),
            )
        })
    }
}

pub fn field_group(
    group: Group,
    rows: impl IntoIterator<Item = FieldRow>,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    FieldSet::group(group.label(), group.label())
        .flex_none()
        .gap(px(5.))
        .debug_selector(move || format!("field-group-{}", group.label()))
        .children(rows.into_iter().enumerate().map(|(index, row)| {
            let name = row.field.name;
            components::selection::field(name, || {
                window.with_element_namespace((group.label().into(), name), |window| {
                    row.render(index == 0, t, window, cx)
                })
            })
        }))
}

fn editor_row(
    row: Stateful<Div>,
    editor: &Editor,
    control: Option<AnyElement>,
    lead: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let field = editor.field;
    let name = field.name;
    let input = control.unwrap_or_else(|| editor.render(t, window, cx));
    let row = row.when_some(editor.focus.as_ref(), |row, focus| {
        row.on_key_down(|event, window, cx| {
            if event.keystroke.key == "escape" {
                window.blur(cx);
                cx.stop_propagation();
                window.prevent_default();
            }
        })
        .when(matches!(field.kind, Kind::Array(_) | Kind::Map(_)), |row| {
            row.track_focus(focus)
        })
        .when(focus.contains_focused(window, cx), |row| {
            row.on_mouse_down_out(|_, window, cx| window.blur(cx))
        })
        .when(
            matches!(field.kind, Kind::Boolean) && !editor.empty,
            |row| {
                let focus = focus.clone();
                let toggle = editor.toggle(&[]);
                row.cursor_pointer().on_click(move |event, window, cx| {
                    window.focus(&focus, cx);
                    toggle(event, window, cx);
                })
            },
        )
        .when(
            matches!(field.kind, Kind::Text | Kind::Number | Kind::Markdown),
            |row| {
                let focus = focus.clone();
                row.cursor_text()
                    .on_click(move |_, window, cx| window.focus(&focus, cx))
            },
        )
    });
    let optional = (field.optional && !lead).then(|| {
        let (icon, action) = if editor.empty {
            (Icon::Plus, "Restore value")
        } else {
            (Icon::XCircle, "Mark empty")
        };
        let trigger = Button::new("mark-empty", action)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconExtraSmall)
            .icon(icon)
            .icon_color(t.muted_foreground)
            .on_click(editor.mark_empty())
            .render(t)
            .when(!editor.empty, |s| {
                s.opacity(0.)
                    .group_hover("property", |s| s.opacity(1.))
                    .focus_visible(|s| s.opacity(1.).shadow(vec![t.focus_ring(0.5)]))
            })
            .debug_selector(move || format!("mark-empty-{name}"));
        Tooltip::new("empty-tip", trigger, action).render(t, window, cx)
    });
    field_row(row, field, lead, input, optional, t)
}

fn field_row(
    row: Stateful<Div>,
    field: Field,
    lead: bool,
    input: impl IntoElement,
    optional: Option<Stateful<Div>>,
    t: Theme,
) -> Stateful<Div> {
    if lead {
        return row.pb(px(10.)).child(input);
    }
    let label = Label::new(field.name)
        .render(t)
        .text_color(t.muted_foreground);
    let line = div()
        .flex()
        .gap(px(8.))
        .items_center()
        .min_h(px(Theme::SMALL_CONTROL_HEIGHT));
    if field.kind.is_block() {
        row.pb(px(7.))
            .child(line.justify_between().child(label).children(optional))
            .child(input)
    } else {
        row.child(
            line.child(label.w(relative(0.37)).max_w(px(162.)).flex_none())
                .child(div().min_w_0().flex_1().child(input))
                .children(optional),
        )
    }
}

pub(super) fn preview(kind: Kind, value: &Value, t: Theme) -> Div {
    let body = div()
        .text_size(px(14.))
        .line_height(px(21.))
        .text_color(t.foreground.blend(t.muted_foreground.opacity(0.15)));
    let empty = || div().text_color(t.muted_foreground).child("Empty");
    match (kind, value) {
        (_, Value::Null) => empty(),
        (Kind::Markdown, Value::String(text)) if !text.is_empty() => {
            body.child(markdown::preview(text, t))
        }
        (Kind::Entity(_), Value::String(name)) => body
            .flex()
            .items_center()
            .gap(px(6.))
            .child(Icon::Box.render(15., t.chart[2]))
            .child(components::selection::text(name.clone())),
        (_, Value::String(text)) if text.is_empty() => {
            div().text_color(t.muted_foreground).child("Empty string")
        }
        (_, Value::String(text)) => body.child(components::selection::text(text.clone())),
        (_, Value::Bool(yes)) => {
            body.child(components::selection::text(if *yes { "Yes" } else { "No" }))
        }
        (Kind::Array(_), Value::Array(values)) if values.is_empty() => empty(),
        (Kind::Array(item), Value::Array(values)) => {
            column().gap(px(4.)).children(values.iter().map(|value| {
                div()
                    .flex()
                    .gap(px(8.))
                    .child(div().text_color(t.muted_foreground).child("•"))
                    .child(preview(*item, value, t).flex_1().min_w_0())
            }))
        }
        (Kind::Map(_), Value::Object(entries)) if entries.is_empty() => empty(),
        (Kind::Map(item), Value::Object(entries)) => {
            column()
                .gap(px(4.))
                .children(entries.iter().map(|(key, value)| {
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(
                            div()
                                .w(relative(0.37))
                                .max_w(px(162.))
                                .text_color(t.muted_foreground)
                                .child(components::selection::text(key.clone())),
                        )
                        .child(preview(*item, value, t).flex_1().min_w_0())
                }))
        }
        _ => body.child(components::selection::text(value.to_string())),
    }
}
