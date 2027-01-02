use super::{Catalog, Draft, Field, Kind, WorkspaceScreen, markdown};
use components::{
    Button, ButtonSize, ButtonVariant, Checkbox, FieldSet, Icon, Input, InputSize, Select,
    Textarea, Theme,
};
use gpui::{
    AnyElement, App, Context, FocusHandle, SharedString, Window, div, prelude::*, px, relative,
};
use serde_json::{Map, Value};
use std::{mem, rc::Rc};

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

    pub fn parse(&self, kind: Kind, catalog: &Catalog) -> Result<Value, String> {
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
                } else if !kind.options(catalog).contains(&text.as_str()) {
                    Err(format!("“{text}” is no longer available."))
                } else {
                    Ok(text.clone().into())
                }
            }
            (Self::Rows(rows), Kind::Array(inner)) => rows
                .iter()
                .map(|(_, item)| item.parse(*inner, catalog))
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
                    values.insert(key.clone(), item.parse(*inner, catalog)?);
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
        editor: &Editor,
        path: &[usize],
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let label = editor.field.name;
        match (self, kind) {
            (Self::Text(text), Kind::Choice(_) | Kind::Entity(_)) => {
                let options: Vec<_> = match kind {
                    Kind::Choice(names) => {
                        names.iter().map(|&s| (s, SharedString::from(s))).collect()
                    }
                    _ => editor.references.clone(),
                };
                let selected = options.iter().position(|(key, _)| key == text);
                let labels = options.iter().map(|(_, label)| label.clone());
                Select::new("choice", labels)
                    .small(true)
                    .selected(selected)
                    .disabled(editor.empty)
                    .placeholder(if text.is_empty() {
                        "Choose an option".into()
                    } else if let Some(label) = &editor.reference_label {
                        label(text).to_string()
                    } else {
                        text.clone()
                    })
                    .on_select(editor.change(path, move |index: &usize| {
                        Edit::Text(options[*index].0.into())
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
                let text = if editor.empty { "" } else { text };
                let mut document = markdown::Document::new(text, t);
                let mut input = Textarea::new("markdown", mem::take(&mut document.text))
                    .highlights(mem::take(&mut document.highlights))
                    .font_family_overrides(mem::take(&mut document.fonts))
                    .bordered(false)
                    .placeholder("Write something…");
                if let Some(on_edit) = editor.on_edit.clone() {
                    let path = path.to_vec();
                    input = input.on_replace(move |range, inserted, _, cx| {
                        let (source, cursor) = document.replace(range.clone(), inserted);
                        on_edit(&path, Edit::Markdown(source, cursor), cx);
                    });
                }
                if path.is_empty()
                    && let Some(focus) = &editor.focus
                {
                    input = input.focus_handle(focus);
                }
                if let Some(cursor) = editor.cursor {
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
                    if editor.empty {
                        String::new()
                    } else {
                        text.clone()
                    },
                )
                .size(InputSize::Small)
                .bordered(false)
                .placeholder(if editor.empty {
                    "Empty"
                } else if number {
                    "Enter a number"
                } else {
                    "Enter text"
                })
                .on_change(editor.change(path, |next: &String| Edit::Text(next.clone())));
                if path.is_empty()
                    && let Some(focus) = &editor.focus
                {
                    input = input.focus_handle(focus);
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
                let focus = editor
                    .focus
                    .as_ref()
                    .filter(|_| path.is_empty())
                    .cloned()
                    .unwrap_or_else(|| components::control_focus("boolean-focus", window, cx));
                Checkbox::new("boolean", label, *checked)
                    .inverted(true)
                    .disabled(editor.empty)
                    .on_click(editor.toggle(path))
                    .render_indicator(t, &focus)
                    .debug_selector(move || format!("editor-{label}"))
                    .into_any_element()
            }
            (Self::Rows(rows), Kind::Array(inner) | Kind::Map(inner)) => {
                let map = matches!(kind, Kind::Map(_));
                let mut list = FieldSet::group("items", label).gap(px(1.));
                let rows = if editor.empty {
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
                            let key =
                                Input::new("key", key.clone())
                                    .bordered(false)
                                    .size(InputSize::Small)
                                    .placeholder("Key")
                                    .on_change(editor.change(path, move |text: &String| {
                                        Edit::Key(i, text.clone())
                                    }))
                                    .render(t, window, cx)
                                    .aria_label(format!("Key {}", i + 1))
                                    .debug_selector(move || format!("editor-key-{i}"))
                                    .when(!stacked, |s| s.w(relative(0.35)));
                            inputs = inputs.when(stacked, |s| s.flex_col()).child(key);
                        }
                        let mut child = path.to_vec();
                        child.push(i);
                        let input = item.input(*inner, editor, &child, t, window, cx);
                        let remove = Button::new("remove", format!("Remove item {}", i + 1))
                            .icon(Icon::Close)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconExtraSmall)
                            .on_click(editor.change(path, move |_| Edit::Remove(i)))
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
                let add = Button::new("add", if map { "Add entry" } else { "Add item" })
                    .icon(Icon::Plus)
                    .size(ButtonSize::ExtraSmall)
                    .variant(ButtonVariant::Ghost)
                    .on_click(editor.change(path, move |_| Edit::Add(*inner)))
                    .render(t)
                    .text_color(t.muted_foreground)
                    .debug_selector(move || format!("editor-add-{label}"));
                list.child(div().flex().child(add)).into_any_element()
            }
            _ => unreachable!("collection input requires an array or map"),
        }
    }
}

enum Edit {
    Text(String),
    Markdown(String, usize),
    Toggle,
    MarkEmpty,
    Key(usize, String),
    Remove(usize),
    Add(Kind),
}

type OnEdit = Rc<dyn Fn(&[usize], Edit, &mut App)>;
type ReferenceLabel = Box<dyn Fn(&str) -> SharedString>;

/// Inputs render the current value and emit changes at a path within that value.
/// Only a live document installs an edit handler.
pub(super) struct Editor {
    pub field: Field,
    value: InputValue,
    pub focus: Option<FocusHandle>,
    pub empty: bool,
    cursor: Option<usize>,
    pub references: Vec<(&'static str, SharedString)>,
    reference_label: Option<ReferenceLabel>,
    on_edit: Option<OnEdit>,
}

impl Editor {
    pub fn new(field: Field, value: &Value) -> Self {
        Self {
            field,
            value: InputValue::new(field.kind, Some(value)),
            empty: field.optional && value.is_null(),
            cursor: None,
            focus: None,
            references: Vec::new(),
            reference_label: None,
            on_edit: None,
        }
    }

    pub fn render(&self, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        self.value.input(self.field.kind, self, &[], t, window, cx)
    }

    fn change<E: 'static>(
        &self,
        path: &[usize],
        edit: impl Fn(&E) -> Edit + 'static,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        let path = path.to_vec();
        let on_edit = self.on_edit.clone();
        move |event, _, cx| {
            if let Some(on_edit) = &on_edit {
                on_edit(&path, edit(event), cx)
            }
        }
    }

    pub fn toggle(
        &self,
        path: &[usize],
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let change = self.change(path, |_| Edit::Toggle);
        move |event, window, cx| {
            change(event, window, cx);
            cx.stop_propagation();
        }
    }

    pub fn mark_empty(&self) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let change = self.change(&[], |_| Edit::MarkEmpty);
        move |event, window, cx| {
            change(event, window, cx);
            cx.stop_propagation();
        }
    }
}

impl Draft {
    pub(super) fn editor(self, catalog: &Catalog, cx: &Context<WorkspaceScreen>) -> Editor {
        let mut kind = self.field.kind;
        while let Kind::Array(inner) | Kind::Map(inner) = kind {
            kind = *inner;
        }
        let mut reference_label: Option<ReferenceLabel> = None;
        let references = if matches!(kind, Kind::Entity(_)) {
            let options = kind
                .options(catalog)
                .into_iter()
                .map(|s| (s, catalog.label(s)))
                .collect();
            // The label of a deleted child can outlive its entry in the picker.
            let catalog = catalog.clone();
            reference_label = Some(Box::new(move |key| catalog.reference_label(key)));
            options
        } else {
            Vec::new()
        };
        let key = self.key();
        let app = cx.weak_entity();
        Editor {
            field: self.field,
            value: self.value,
            focus: Some(self.focus),
            empty: self.empty,
            cursor: self.cursor,
            references,
            reference_label,
            on_edit: Some(Rc::new(move |path, edit, cx| {
                let _ = app.update(cx, |g, cx| {
                    Draft::update(g, key, cx, |draft| draft.apply(path, edit));
                });
            })),
        }
    }

    fn apply(&mut self, path: &[usize], edit: Edit) {
        let Some(value) = self.value.at_path(path) else {
            return;
        };
        let empty = self.empty;
        self.empty = false;
        match (edit, value) {
            (Edit::Text(text), value) => *value = InputValue::Text(text),
            (Edit::Markdown(text, cursor), value) => {
                *value = InputValue::Text(text);
                self.cursor = Some(cursor);
            }
            (Edit::Toggle, InputValue::Boolean(checked)) => *checked = !*checked,
            (Edit::MarkEmpty, _) => self.empty = !empty,
            (Edit::Key(i, key), InputValue::Rows(rows)) => rows[i].0 = key,
            (Edit::Remove(i), InputValue::Rows(rows)) => {
                rows.remove(i);
            }
            (Edit::Add(kind), InputValue::Rows(rows)) => {
                if empty {
                    rows.clear();
                }
                rows.push((String::new(), InputValue::new(kind, None)));
            }
            _ => unreachable!("editor and field type must agree"),
        }
    }
}

#[cfg(test)]
mod tests;
