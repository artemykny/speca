use super::{Draft, Field, Group, Kind, column, heading, markdown, section};
use crate::{WorkspaceScreen, entities::CustomType, models::fields::Schema};
use components::{Button, ButtonSize, ButtonVariant, FieldSet, Icon, Label, Theme, Tooltip};
use gpui::{Context, Div, Stateful, Window, div, prelude::*, px, relative};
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
    let mut items = fields
        .iter()
        .filter(|(field, _)| field.group == group)
        .peekable();
    items.peek()?;
    Some(
        FieldSet::group(group.label(), group.label())
            .flex_none()
            .gap(px(5.))
            .children(items.enumerate().map(|(index, (field, value))| {
                let lead =
                    group == Group::Content && index == 0 && matches!(field.kind, Kind::Markdown);
                let draft = editable.then(|| Draft::load(g, entity, *field, cx));
                let name = field.name;
                components::selection::field(name, || {
                    window.with_element_namespace((group.label().into(), name), |window| {
                        let problem = draft
                            .as_ref()
                            .and_then(|draft| draft.result(&g.sidebar.catalog).err())
                            .or_else(|| {
                                field
                                    .problem(value.as_ref(), &g.sidebar.catalog)
                                    .map(str::to_owned)
                            });
                        let highlight =
                            g.session().editor.read(cx).highlight.as_ref().filter(|h| {
                                group == Group::Content && h.entity == entity && h.field == name
                            });
                        let row = column()
                            .when_some(highlight, |s, h| {
                                s.mx(px(-6.))
                                    .px(px(6.))
                                    .rounded(px(Theme::RADIUS_MD))
                                    .bg(g.theme.selection_fill())
                                    .when_some(h.reveal.take(), |s, scroll| {
                                        super::reveal_row(s, scroll, h.bottom_inset)
                                    })
                            })
                            .id(name)
                            .group("property")
                            .debug_selector(|| {
                                if highlight.is_some() {
                                    format!("highlight-field-{name}")
                                } else {
                                    format!("field-{name}")
                                }
                            })
                            .gap(px(4.));
                        let row = if let Some(draft) = draft {
                            editor(row, &draft, lead, g, window, cx)
                        } else {
                            let input = preview(
                                field.kind,
                                value.as_ref().unwrap_or(&Value::Null),
                                g.theme,
                            );
                            field_row(row, *field, lead, input, None, g.theme)
                        };
                        row.when_some(problem, |s, error| {
                            s.child(
                                components::Field::error_message(error, g.theme)
                                    .debug_selector(|| "field-error".into()),
                            )
                        })
                    })
                })
            })),
    )
}

fn editor(
    row: Stateful<Div>,
    draft: &Draft,
    lead: bool,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let field = draft.field;
    let name = field.name;
    let input = draft.render_input(g, window, cx);
    let row = row
        .on_key_down(|event, window, cx| {
            if event.keystroke.key == "escape" {
                window.blur(cx);
                cx.stop_propagation();
                window.prevent_default();
            }
        })
        .when(matches!(field.kind, Kind::Array(_) | Kind::Map(_)), |row| {
            row.track_focus(&draft.focus)
        })
        .when(draft.focus.contains_focused(window, cx), |row| {
            row.on_mouse_down_out(|_, window, cx| window.blur(cx))
        })
        .when(matches!(field.kind, Kind::Boolean) && !draft.empty, |row| {
            let focus = draft.focus.clone();
            let toggle = draft.toggle(&[], cx);
            row.cursor_pointer().on_click(move |event, window, cx| {
                window.focus(&focus, cx);
                toggle(event, window, cx);
            })
        })
        .when(
            matches!(field.kind, Kind::Text | Kind::Number | Kind::Markdown),
            |row| {
                let focus = draft.focus.clone();
                row.cursor_text()
                    .on_click(move |_, window, cx| window.focus(&focus, cx))
            },
        );
    let optional = (field.optional && !lead).then(|| {
        let key = draft.key();
        let (icon, action) = if draft.empty {
            (Icon::Plus, "Restore value")
        } else {
            (Icon::XCircle, "Mark empty")
        };
        let trigger = Button::new("mark-empty", action)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconExtraSmall)
            .icon(icon)
            .icon_color(t.muted_foreground)
            .on_click(cx.listener(move |g, _, _, cx| {
                cx.stop_propagation();
                Draft::update(g, key, cx, |draft| draft.empty = !draft.empty);
            }))
            .render(t)
            .when(!draft.empty, |s| {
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

pub(super) fn definition(schema: &Schema, custom: Option<&CustomType>, t: Theme) -> Div {
    let mut doc = column().gap(px(20.)).child(
        section("Package", t)
            .border_t_0()
            .pt_0()
            .child(heading("Package"))
            .child(custom.map_or_else(
                || "Workspace".to_owned(),
                |ty| format!("{} · Rust SDK", ty.package),
            ))
            .when_some(custom, |s, ty| {
                s.child(format!("Type ID · {}", ty.id))
                    .child(format!("View · {}", ty.view))
                    .when(!ty.operations.is_empty(), |s| {
                        s.child(format!("Operations · {}", ty.operations.join(", ")))
                    })
            }),
    );
    for (group, title) in [
        (Group::Brief, "Brief fields"),
        (Group::Content, "Content fields"),
    ] {
        let items = schema.fields.iter().filter(|field| field.group == group);
        doc = doc.child(
            section(title, t)
                .child(heading(title))
                .children(items.map(|field| {
                    let description = match field.kind {
                        Kind::Choice(options) => Some(options.join(" · ")),
                        _ => None,
                    };
                    column()
                        .gap(px(3.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap(px(8.))
                                .child(Label::new(field.name).render(t))
                                .child(
                                    div()
                                        .text_color(t.muted_foreground)
                                        .child(components::selection::text(field.kind.label())),
                                )
                                .child(
                                    div()
                                        .ml_auto()
                                        .text_color(t.muted_foreground)
                                        .text_size(px(12.))
                                        .child(if field.optional {
                                            "Optional"
                                        } else {
                                            "Required"
                                        }),
                                ),
                        )
                        .when_some(description, |s, text| {
                            s.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(t.muted_foreground)
                                    .child(text),
                            )
                        })
                })),
        );
    }
    let children = schema.children;
    doc.child(
        section("Child fields", t)
            .child(heading("Child fields"))
            .when(children.is_empty(), |s| {
                s.child(div().text_color(t.muted_foreground).child("None"))
            })
            .children(children.iter().map(|field| {
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .child(Label::new(field.name).render(t))
                    .child(
                        div()
                            .text_color(t.muted_foreground)
                            .child(components::selection::text(
                                field.kind.unwrap_or("Any entity"),
                            )),
                    )
            })),
    )
}
