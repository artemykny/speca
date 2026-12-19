use super::{Draft, DraftKey, Gallery, Kind, markdown};
use components::{
    Button, ButtonSize, ButtonVariant, Checkbox, FieldSet, Icon, Input, InputSize, Select,
    Textarea, Theme,
};
use gpui::{AnyElement, App, Context, Window, div, prelude::*, px, relative};
use serde_json::{Map, Value};
use std::mem;

// Keep partial numbers and duplicate keys editable without replacing the last valid value.
#[derive(Clone)]
pub(super) enum InputValue {
    Text(String),
    Boolean(bool),
    Rows(Vec<(String, InputValue)>),
}

impl InputValue {
    pub fn new(kind: Kind, original: Option<&Value>) -> Self {
        let value = original.unwrap_or(&Value::Null);
        match kind {
            Kind::Boolean => Self::Boolean(value.as_bool().unwrap_or_default()),
            Kind::Array(inner) => Self::Rows(
                value
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|v| (String::new(), Self::new(*inner, Some(v))))
                    .collect(),
            ),
            Kind::Map(inner) => Self::Rows(
                value
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(key, v)| (key.clone(), Self::new(*inner, Some(v))))
                    .collect(),
            ),
            Kind::Number if value.is_number() => Self::Text(value.to_string()),
            _ => Self::Text(value.as_str().unwrap_or_default().into()),
        }
    }

    pub fn parse(&self, kind: Kind) -> Result<Value, String> {
        match (self, kind) {
            (Self::Text(text), Kind::Text | Kind::Markdown) => Ok(text.clone().into()),
            (Self::Text(text), Kind::Number) => text
                .trim()
                .parse()
                .map(Value::Number)
                .map_err(|_| "Enter a valid number.".into()),
            (Self::Boolean(checked), Kind::Boolean) => Ok((*checked).into()),
            (Self::Text(text), Kind::Choice(_) | Kind::Entity(_)) => {
                if text.is_empty() {
                    Err("Choose an option.".into())
                } else if !kind.options().contains(&text.as_str()) {
                    Err(format!("“{text}” is no longer available."))
                } else {
                    Ok(text.clone().into())
                }
            }
            (Self::Rows(rows), Kind::Array(inner)) => rows
                .iter()
                .map(|(_, item)| item.parse(*inner))
                .collect::<Result<_, _>>()
                .map(Value::Array),
            (Self::Rows(rows), Kind::Map(inner)) => {
                let mut values = Map::new();
                for (key, item) in rows {
                    if key.trim().is_empty() {
                        return Err("Enter a key for each value.".into());
                    }
                    if values.contains_key(key) {
                        return Err(format!("The key “{key}” appears more than once."));
                    }
                    values.insert(key.clone(), item.parse(*inner)?);
                }
                Ok(Value::Object(values))
            }
            _ => Err("The value doesn’t match this field’s type.".into()),
        }
    }

    fn at_path(&mut self, path: &[usize]) -> Option<&mut Self> {
        let mut item = self;
        for &i in path {
            let Self::Rows(rows) = item else { return None };
            item = &mut rows.get_mut(i)?.1;
        }
        Some(item)
    }

    fn input(
        &self,
        kind: Kind,
        draft: &Draft,
        path: &[usize],
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Gallery>,
    ) -> AnyElement {
        let label = draft.field.name;
        let key = draft.key();
        match (self, kind) {
            (Self::Text(text), Kind::Choice(_) | Kind::Entity(_)) => {
                let options = kind.options();
                let selected = options.iter().position(|&s| s == text);
                Select::new("choice", options.iter().copied())
                    .small(true)
                    .selected(selected)
                    .disabled(draft.empty)
                    .placeholder(if text.is_empty() {
                        "Choose an option".into()
                    } else {
                        text.clone()
                    })
                    .on_select(change(cx, key, path, move |value, index: &usize| {
                        *value = Self::Text(options[*index].into());
                    }))
                    .render(t, window, cx)
                    .aria_label(label)
                    .w_full()
                    .border_0()
                    .px_0()
                    .text_size(px(14.))
                    .debug_selector(move || format!("editor-{label}"))
                    .into_any_element()
            }
            (Self::Text(text), Kind::Markdown) => {
                let text = if draft.empty { "" } else { text };
                let mut document = markdown::Document::new(text, t);
                let root = path.is_empty();
                let path = path.to_vec();
                let gallery = cx.weak_entity();
                let mut input = Textarea::new("markdown", mem::take(&mut document.text))
                    .highlights(mem::take(&mut document.highlights))
                    .font_family_overrides(mem::take(&mut document.fonts))
                    .bordered(false)
                    .placeholder("Write something…")
                    .on_replace(move |range, inserted, _, cx| {
                        let (source, cursor) = document.replace(range.clone(), inserted);
                        let _ = gallery.update(cx, |g, cx| {
                            Draft::update(g, key, cx, |draft| {
                                if let Some(value) = draft.value.at_path(&path) {
                                    draft.empty = false;
                                    *value = Self::Text(source);
                                    draft.cursor = Some(cursor);
                                }
                            });
                        });
                    });
                if root {
                    input = input.focus_handle(&draft.focus);
                }
                if let Some(cursor) = draft.cursor {
                    input = input.cursor_on_sync(cursor);
                }
                input
                    .render(t, window, cx)
                    .py_0()
                    .min_h(px(21.))
                    .line_height(px(21.))
                    .aria_label(label)
                    .debug_selector(move || format!("editor-{label}"))
                    .into_any_element()
            }
            (Self::Text(text), _) => {
                let number = matches!(kind, Kind::Number);
                let mut input = Input::new(
                    "text",
                    if draft.empty {
                        String::new()
                    } else {
                        text.clone()
                    },
                )
                .size(InputSize::Small)
                .bordered(false)
                .placeholder(if draft.empty {
                    "Empty"
                } else if number {
                    "Enter a number"
                } else {
                    "Enter text"
                })
                .on_change(change(cx, key, path, |value, next: &String| {
                    *value = Self::Text(next.clone())
                }));
                if path.is_empty() {
                    input = input.focus_handle(&draft.focus);
                }
                input
                    .render(t, window, cx)
                    .text_size(px(14.))
                    .line_height(px(21.))
                    .aria_label(label)
                    .debug_selector(move || format!("editor-{label}"))
                    .into_any_element()
            }
            (Self::Boolean(checked), _) => {
                let focus = if path.is_empty() {
                    draft.focus.clone()
                } else {
                    super::super::input::focus(window, cx)
                };
                Checkbox::new("boolean", label, *checked)
                    .inverted(true)
                    .disabled(draft.empty)
                    .on_click(draft.toggle(path, cx))
                    .render_indicator(t, &focus)
                    .debug_selector(move || format!("editor-{label}"))
                    .into_any_element()
            }
            (Self::Rows(rows), Kind::Array(inner) | Kind::Map(inner)) => {
                let map = matches!(kind, Kind::Map(_));
                let mut list = FieldSet::group("items", label).gap(px(1.));
                let rows = if draft.empty {
                    &[][..]
                } else {
                    rows.as_slice()
                };
                for (i, (key, item)) in rows.iter().enumerate() {
                    let id = ("item", i);
                    let row = window.with_element_namespace(id, |window| {
                        let mut inputs = div().flex().flex_1().min_w_0().gap(px(8.));
                        if map {
                            let stacked = inner.is_block();
                            let key = Input::new("key", key.clone())
                                .bordered(false)
                                .size(InputSize::Small)
                                .placeholder("Key")
                                .on_change(change(
                                    cx,
                                    draft.key(),
                                    path,
                                    move |value, text: &String| {
                                        if let Self::Rows(rows) = value {
                                            rows[i].0.clone_from(text);
                                        }
                                    },
                                ))
                                .render(t, window, cx)
                                .aria_label(format!("Key {}", i + 1))
                                .debug_selector(move || format!("editor-key-{i}"))
                                .when(!stacked, |s| s.w(relative(0.35)));
                            inputs = inputs.when(stacked, |s| s.flex_col()).child(key);
                        }
                        let mut child = path.to_vec();
                        child.push(i);
                        let input = item.input(*inner, draft, &child, t, window, cx);
                        let remove = Button::new("remove", format!("Remove item {}", i + 1))
                            .icon(Icon::Close)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconExtraSmall)
                            .on_click(change(cx, draft.key(), path, move |value, _| {
                                if let Self::Rows(rows) = value {
                                    rows.remove(i);
                                }
                            }))
                            .render(t)
                            .opacity(0.)
                            .group_hover("item", |s| s.opacity(1.))
                            .focus_visible(|s| s.opacity(1.).shadow(vec![t.focus_ring(0.5)]))
                            .debug_selector(move || format!("editor-remove-{label}-{i}"));
                        div()
                            .id(id)
                            .group("item")
                            .flex()
                            .gap(px(6.))
                            .items_start()
                            .child(
                                inputs.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .debug_selector(move || format!("editor-item-{label}-{i}"))
                                        .child(input),
                                ),
                            )
                            .child(remove)
                    });
                    list = list.child(row);
                }
                let empty = draft.empty;
                let add = Button::new("add", if map { "Add entry" } else { "Add item" })
                    .icon(Icon::Plus)
                    .size(ButtonSize::ExtraSmall)
                    .variant(ButtonVariant::Ghost)
                    .on_click(change(cx, draft.key(), path, move |value, _| {
                        if let Self::Rows(rows) = value {
                            if empty {
                                rows.clear();
                            }
                            rows.push((String::new(), Self::new(*inner, None)));
                        }
                    }))
                    .render(t)
                    .text_color(t.muted_foreground)
                    .debug_selector(move || format!("editor-add-{label}"));
                list.child(div().flex().child(add)).into_any_element()
            }
            _ => unreachable!("collection input requires an array or map"),
        }
    }
}

impl Draft {
    pub(super) fn toggle(
        &self,
        path: &[usize],
        cx: &Context<Gallery>,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let change = change(cx, self.key(), path, |value, _| {
            if let InputValue::Boolean(checked) = value {
                *checked = !*checked;
            }
        });
        move |event, window, cx| {
            change(event, window, cx);
            cx.stop_propagation();
        }
    }

    pub(super) fn render_input(
        &self,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Gallery>,
    ) -> AnyElement {
        let kind = self.field.kind;
        self.value.input(kind, self, &[], t, window, cx)
    }
}

fn change<E: 'static>(
    cx: &Context<Gallery>,
    key: DraftKey,
    path: &[usize],
    apply: impl Fn(&mut InputValue, &E) + 'static,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    let path = path.to_vec();
    cx.listener(move |g, event, _, cx| {
        Draft::update(g, key, cx, |draft| {
            if let Some(value) = draft.value.at_path(&path) {
                draft.empty = false;
                apply(value, event);
            }
        });
    })
}

#[test]
fn nested_values_keep_their_types_and_reject_invalid_entries() {
    use serde_json::json;
    let kind = Kind::Map(&Kind::Array(&Kind::Number));
    let source = json!({"steps": [-1, 0.25, 4], "empty": []});
    let mut draft = InputValue::new(kind, Some(&source));
    assert_eq!(draft.parse(kind).unwrap(), source);
    if let InputValue::Rows(rows) = &mut draft {
        rows[0].0 = rows[1].0.clone();
    }
    assert!(draft.parse(kind).is_err());
    for (kind, raw) in [
        (Kind::Map(&Kind::Boolean), json!({"": true})),
        (Kind::Number, json!("3.2.1")),
        (Kind::Number, json!("NaN")),
        (Kind::Choice(&["Draft", "Approved"]), json!("Retired")),
        (Kind::Choice(&["Draft"]), Value::Null),
    ] {
        assert!(InputValue::new(kind, Some(&raw)).parse(kind).is_err());
    }
}
