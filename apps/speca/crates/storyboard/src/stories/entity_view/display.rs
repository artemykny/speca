use super::{Field, Group, Kind, column, edit, heading, markdown, section};
use crate::Gallery;
use components::{Icon, Theme};
use gpui::{Context, Div, FontWeight, Stateful, div, prelude::*, px, relative};
use serde_json::Value;

#[derive(Clone, Copy)]
pub(super) enum Fields {
    Content,
    Brief,
    ChildBrief(&'static str),
}

pub(super) fn group(
    section: Fields,
    fields: &[(Field, Option<Value>)],
    t: Theme,
    cx: &Context<Gallery>,
) -> Option<Stateful<Div>> {
    let group = match section {
        Fields::Content => Group::Content,
        Fields::Brief | Fields::ChildBrief(_) => Group::Brief,
    };
    let mut items = fields
        .iter()
        .filter(|(field, _)| field.group == group)
        .peekable();
    items.peek()?;
    Some(
        column()
            .id(group.label())
            .role(gpui::Role::Group)
            .aria_label(group.label())
            .gap(px(5.))
            .children(items.enumerate().map(|(index, (field, value))| {
                let lead = !matches!(section, Fields::Brief)
                    && index == 0
                    && matches!(field.kind, Kind::Markdown);
                field_row(section, *field, value.as_ref(), lead, t, cx)
            })),
    )
}

fn field_row(
    section: Fields,
    field: Field,
    value: Option<&Value>,
    lead: bool,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let name = field.name;
    let block = field.kind.is_block();
    let label = div()
        .text_size(px(13.))
        .line_height(px(19.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.muted_foreground)
        .child(name);
    let action = match section {
        Fields::ChildBrief(_) => None,
        Fields::Content | Fields::Brief => Some(edit(field, value.cloned(), t, cx)),
    };
    let content = match value {
        Some(value) => preview(field.kind, value, t),
        None => div().text_color(t.destructive).child("Unset"),
    };
    let mut row = column()
        .id(name)
        .debug_selector(move || match section {
            Fields::ChildBrief(path) => format!("child-field-{path}-{name}"),
            _ => format!("field-{name}"),
        })
        .gap(px(4.));
    if lead {
        row = row
            .when(matches!(section, Fields::Content), |s| s.pb(px(10.)))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .child(content.flex_1().min_w_0())
                    .children(action),
            );
    } else if block {
        row = row
            .pb(px(7.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(label)
                    .children(action),
            )
            .child(content);
    } else {
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .min_h(px(28.))
                .child(label.w(relative(0.37)).max_w(px(162.)).flex_none())
                .child(content.flex_1().min_w_0())
                .children(action),
        );
    }
    row.when_some(field.problem(value), |s, message| {
        s.child(
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(t.destructive)
                .child(message),
        )
    })
}

fn preview(kind: Kind, value: &Value, t: Theme) -> Div {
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
            .child(name.clone()),
        (_, Value::String(text)) if text.is_empty() => {
            div().text_color(t.muted_foreground).child("Empty string")
        }
        (_, Value::String(text)) => body.child(text.clone()),
        (_, Value::Bool(yes)) => body.child(if *yes { "Yes" } else { "No" }),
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
                                .child(key.clone()),
                        )
                        .child(preview(*item, value, t).flex_1().min_w_0())
                }))
        }
        _ => body.child(value.to_string()),
    }
}

pub(super) fn definition(name: &str, t: Theme) -> Div {
    let schema = super::sample::schema(name);
    let mut doc = column().gap(px(20.)).child(
        section("Package", t)
            .border_t_0()
            .pt_0()
            .child(heading("Package"))
            .child("Workspace"),
    );
    for (group, title) in [
        (Group::Brief, "Brief fields"),
        (Group::Content, "Content fields"),
    ] {
        let items = schema.iter().filter(|field| field.group == group);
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
                                .child(div().font_weight(FontWeight::MEDIUM).child(field.name))
                                .child(
                                    div()
                                        .text_color(t.muted_foreground)
                                        .child(field.kind.label()),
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
    let children = super::sample::child_fields(name);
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
                    .child(div().font_weight(FontWeight::MEDIUM).child(field.name))
                    .child(
                        div()
                            .text_color(t.muted_foreground)
                            .child(field.kind.unwrap_or("Any entity")),
                    )
            })),
    )
}
