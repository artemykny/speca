use super::{Draft, Gallery, Kind, View};
use components::{
    Button, ButtonSize, ButtonVariant, Checkbox, FieldSet, Icon, Input, Select, Textarea, Theme,
};
use gpui::{AnyElement, App, Context, Window, div, prelude::*, px, relative};
use serde_json::{Map, Value};

// Keep partial numbers and duplicate map keys editable until the user can save.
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
        match (self, kind) {
            (Self::Text(text), Kind::Choice(_) | Kind::Entity(_)) => {
                let options = kind.options();
                let selected = options.iter().position(|&s| s == text);
                Select::new("choice", options.iter().copied())
                    .selected(selected)
                    .disabled(draft.empty)
                    .invalid(!draft.empty && selected.is_none() && !text.is_empty())
                    .placeholder(if text.is_empty() {
                        "Choose an option".into()
                    } else {
                        text.clone()
                    })
                    .on_select(change(cx, path, move |value, index: &usize| {
                        *value = Self::Text(options[*index].into());
                    }))
                    .render(t, window, cx)
                    .aria_label(label)
                    .w_full()
                    .debug_selector(|| "editor-choice".into())
                    .into_any_element()
            }
            (Self::Text(text), _) => {
                let edit = change(cx, path, |value, next: &String| {
                    *value = Self::Text(next.clone())
                });
                if matches!(kind, Kind::Markdown) {
                    Textarea::new("markdown", text.clone())
                        .disabled(draft.empty)
                        .placeholder("Write Markdown")
                        .on_change(edit)
                        .render(t, window, cx)
                        .h(px(if path.is_empty() { 208. } else { 100. }))
                        .aria_label(label)
                        .debug_selector(|| "editor-markdown".into())
                        .into_any_element()
                } else {
                    let number = matches!(kind, Kind::Number);
                    Input::new("text", text.clone())
                        .disabled(draft.empty)
                        .placeholder(if number {
                            "Enter a number"
                        } else {
                            "Enter text"
                        })
                        .invalid(
                            !draft.empty && number && !text.is_empty() && self.parse(kind).is_err(),
                        )
                        .on_change(edit)
                        .render(t, window, cx)
                        .aria_label(label)
                        .debug_selector(|| "editor-text".into())
                        .into_any_element()
                }
            }
            (Self::Boolean(checked), _) => {
                let next = !checked;
                Checkbox::new("boolean", label, *checked)
                    .disabled(draft.empty)
                    .on_click(change(cx, path, move |value, _| {
                        *value = Self::Boolean(next)
                    }))
                    .render(t)
                    .debug_selector(|| "editor-boolean".into())
                    .into_any_element()
            }
            (Self::Rows(rows), Kind::Array(inner) | Kind::Map(inner)) => {
                let map = matches!(kind, Kind::Map(_));
                let mut list = FieldSet::group("items", label).gap(px(10.));
                for (i, (key, item)) in rows.iter().enumerate() {
                    let id = ("item", i);
                    let row = window.with_element_namespace(id, |window| {
                        let mut inputs = div().flex().flex_1().min_w_0().gap(px(8.));
                        if map {
                            let stacked = inner.is_block();
                            let key = Input::new("key", key.clone())
                                .disabled(draft.empty)
                                .placeholder("Key")
                                .on_change(change(cx, path, move |value, text: &String| {
                                    if let Self::Rows(rows) = value {
                                        rows[i].0.clone_from(text);
                                    }
                                }))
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
                            .disabled(draft.empty)
                            .icon(Icon::Close)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSmall)
                            .on_click(change(cx, path, move |value, _| {
                                if let Self::Rows(rows) = value {
                                    rows.remove(i);
                                }
                            }))
                            .render(t)
                            .debug_selector(move || format!("editor-remove-{i}"));
                        div()
                            .id(id)
                            .flex()
                            .gap(px(6.))
                            .items_start()
                            .child(
                                inputs.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .debug_selector(move || format!("editor-item-{i}"))
                                        .child(input),
                                ),
                            )
                            .child(remove)
                    });
                    list = list.child(row);
                }
                let add = Button::new("add", if map { "Add entry" } else { "Add item" })
                    .disabled(draft.empty)
                    .icon(Icon::Plus)
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Outline)
                    .on_click(change(cx, path, move |value, _| {
                        if let Self::Rows(rows) = value {
                            rows.push((String::new(), Self::new(*inner, None)));
                        }
                    }))
                    .render(t)
                    .debug_selector(|| "editor-add".into());
                list.child(div().flex().child(add)).into_any_element()
            }
            _ => unreachable!("collection input requires an array or map"),
        }
    }
}

impl Draft {
    pub(super) fn render_input(
        &self,
        t: Theme,
        window: &mut Window,
        cx: &mut Context<Gallery>,
    ) -> AnyElement {
        let kind = self.field.kind;
        div()
            .debug_selector(|| "entity-editor".into())
            .child(self.value.input(kind, self, &[], t, window, cx))
            .into_any_element()
    }
}

fn change<E: 'static>(
    cx: &Context<Gallery>,
    path: &[usize],
    apply: impl Fn(&mut InputValue, &E) + 'static,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    let path = path.to_vec();
    cx.listener(move |g, event, _, cx| {
        g.story.state::<View>(cx).update(cx, |view, _| {
            let Some(draft) = &mut view.draft else { return };
            let mut value = &mut draft.value;
            for &i in &path {
                let InputValue::Rows(rows) = value else {
                    return;
                };
                value = &mut rows[i].1;
            }
            apply(value, event);
        });
        cx.notify();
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
