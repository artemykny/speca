use super::{Catalog, Gallery, Section, Story, StoryState};
use gpui::{AnyElement, App, AppContext, Context, SharedString, Window, div, prelude::*};
use serde_json::Value;
use std::{borrow::Cow, cell::RefCell, collections::HashMap, rc::Rc};

type Defaults = &'static [(&'static str, &'static str)];

/// The first argument names the property in the inspector and in [`crate::Host`].
#[derive(Clone, Copy)]
pub enum Control {
    /// Labels and the zero-based index of the default choice.
    Choice(&'static str, &'static [&'static str], usize),
    Toggle(&'static str, bool),
    Text(&'static str, &'static str),
    /// Default, minimum and maximum (inclusive).
    Number(&'static str, i32, i32, i32),
    /// Component story names with their local overrides. The first is selected.
    Slot(&'static str, &'static [&'static str], &'static [Defaults]),
}

impl Control {
    pub fn name(&self) -> &'static str {
        self.initial().0
    }

    pub fn initial(&self) -> (&'static str, usize) {
        match *self {
            Self::Choice(name, _, index) => (name, index),
            Self::Toggle(name, on) => (name, on.into()),
            Self::Text(name, _) | Self::Number(name, ..) | Self::Slot(name, ..) => (name, 0),
        }
    }

    // Use labels across builds so that reordering options preserves selections.
    pub(crate) fn encode(&self, index: usize) -> Value {
        match *self {
            Self::Choice(_, labels, _) | Self::Slot(_, labels, _) => {
                labels.get(index).copied().into()
            }
            Self::Toggle(_, _) => (index != 0).into(),
            Self::Text(_, text) => text.into(),
            Self::Number(_, value, ..) => value.to_string().into(),
        }
    }

    pub(crate) fn index(&self, value: &Value) -> Option<usize> {
        match self {
            Self::Choice(_, labels, _) | Self::Slot(_, labels, _) => {
                let name = value.as_str()?;
                labels.iter().position(|&label| label == name)
            }
            Self::Toggle(_, _) => Some(value.as_bool()?.into()),
            _ => None,
        }
    }

    fn valid_default(&self, value: &Value) -> bool {
        if let Self::Number(_, _, min, max) = *self {
            return value
                .as_str()
                .and_then(|s| s.parse::<i32>().ok())
                .is_some_and(|n| (min..=max).contains(&n));
        }
        self.accepts(value)
    }

    fn accepts(&self, value: &Value) -> bool {
        match self {
            Self::Text(..) => value.is_string(),
            // Incomplete drafts are editable. A choice label from an older
            // catalog must not replace the number when comparing or rebuilding.
            Self::Number(..) => value.as_str().is_some_and(|s| {
                s.strip_prefix('-')
                    .unwrap_or(s)
                    .bytes()
                    .all(|c| c.is_ascii_digit())
            }),
            _ => self.index(value).is_some(),
        }
    }
}

struct Field {
    control: &'static Control,
    value: Value,
}

// A child renderer and its parent inspector edit the same values. Including
// the component name in each path keeps alternatives and sibling slots apart.
pub(super) struct Properties {
    prefix: String,
    fields: Rc<RefCell<HashMap<String, Field>>>,
}

fn component<C: Catalog>(name: &str) -> Option<&'static Story<C>> {
    if name == "None" {
        return None;
    }
    C::STORIES
        .iter()
        .find(|s| s.section == Section::Components && s.name == name)
}

impl Properties {
    pub(super) fn new<C: Catalog>(definition: &'static Story<C>, overrides: &[Control]) -> Self {
        let mut fields = HashMap::new();
        Self::collect(definition, "", &mut fields, &mut Vec::new());
        for control in overrides {
            let field = fields
                .get_mut(control.name())
                .expect("Unknown preset property");
            let key = control.name();
            let value = control.encode(control.initial().1);
            assert!(
                field.control.valid_default(&value),
                "Invalid preset for {key}"
            );
            field.value = value;
            if let Control::Slot(_, names, defaults) = *control {
                let ([name], [overrides]) = (names, defaults) else {
                    panic!("Select one component in a slot preset");
                };
                Self::apply_defaults(&mut fields, &format!("{key}/{name}/"), overrides);
            }
        }
        Self {
            prefix: String::new(),
            fields: Rc::new(RefCell::new(fields)),
        }
    }

    fn collect<C: Catalog>(
        story: &'static Story<C>,
        prefix: &str,
        fields: &mut HashMap<String, Field>,
        parents: &mut Vec<&'static str>,
    ) {
        assert!(
            !parents.contains(&story.name),
            "Recursive slot in {}",
            story.name
        );
        parents.push(story.name);
        for control in story.controls {
            let key = format!("{prefix}{}", control.name());
            let value = control.encode(control.initial().1);
            assert!(control.valid_default(&value), "Invalid default for {key}");
            assert!(
                fields
                    .insert(key.clone(), Field { control, value })
                    .is_none(),
                "Duplicate property {key}"
            );
            let Control::Slot(_, names, defaults) = *control else {
                continue;
            };
            assert_eq!(names.len(), defaults.len());
            for (&name, &defaults) in names.iter().zip(defaults) {
                if name == "None" {
                    assert!(defaults.is_empty());
                    continue;
                }
                let child = component::<C>(name)
                    .unwrap_or_else(|| panic!("Unknown component {name} in {key}"));
                let path = format!("{key}/{name}/");
                Self::collect(child, &path, fields, parents);
                Self::apply_defaults(fields, &path, defaults);
            }
        }
        parents.pop();
    }

    fn apply_defaults(fields: &mut HashMap<String, Field>, path: &str, defaults: Defaults) {
        for &(label, text) in defaults {
            let field = fields
                .get_mut(&format!("{path}{label}"))
                .unwrap_or_else(|| panic!("Unknown property {path}{label}"));
            let value = match field.control {
                Control::Toggle(..) => Value::Bool(text.parse().expect("Expected true or false")),
                _ => Value::from(text),
            };
            assert!(
                field.control.valid_default(&value),
                "Invalid {path}{label}: {text}"
            );
            field.value = value;
        }
    }

    fn key<'a>(&self, key: &'a str) -> Cow<'a, str> {
        if self.prefix.is_empty() {
            Cow::Borrowed(key)
        } else {
            Cow::Owned(format!("{}{key}", self.prefix))
        }
    }

    pub(super) fn index(&self, key: &str) -> Option<usize> {
        let fields = self.fields.borrow();
        let field = fields.get(self.key(key).as_ref())?;
        field.control.index(&field.value)
    }

    pub(super) fn set_index(&self, key: &str, index: usize) -> bool {
        let mut fields = self.fields.borrow_mut();
        let Some(field) = fields.get_mut(self.key(key).as_ref()) else {
            return false;
        };
        let value = field.control.encode(index);
        if field.control.index(&value).is_some() {
            field.value = value;
        }
        true
    }
}

impl<C: Catalog> StoryState<C> {
    pub(crate) fn properties(&self) -> HashMap<String, Value> {
        self.props
            .fields
            .borrow()
            .iter()
            .map(|(key, field)| (key.clone(), field.value.clone()))
            .collect()
    }

    /// Read a property relative to the story, e.g. `Action/Button/Label`.
    pub fn property(&self, key: &str) -> Option<Value> {
        self.props
            .fields
            .borrow()
            .get(self.props.key(key).as_ref())
            .map(|f| f.value.clone())
    }

    pub(crate) fn accepts_property(&self, key: &str, value: &Value) -> bool {
        self.props
            .fields
            .borrow()
            .get(self.props.key(key).as_ref())
            .is_some_and(|f| f.control.accepts(value))
    }

    /// Return false for unknown keys, types or choices in another revision.
    pub fn set_property(&mut self, key: &str, value: Value) -> bool {
        let mut fields = self.props.fields.borrow_mut();
        let Some(field) = fields.get_mut(self.props.key(key).as_ref()) else {
            return false;
        };
        if !field.control.accepts(&value) {
            return false;
        }
        field.value = value;
        true
    }

    pub fn set_text(&mut self, key: &str, value: String) {
        self.set_property(key, Value::String(value));
    }
}

impl<C: Catalog> Gallery<C> {
    pub(crate) fn control_rows(&self, cx: &App) -> Vec<(String, usize, &'static Control)> {
        fn visit<C: Catalog>(
            gallery: &Gallery<C>,
            cx: &App,
            story: &'static Story<C>,
            prefix: &str,
            depth: usize,
            rows: &mut Vec<(String, usize, &'static Control)>,
        ) {
            for control in story.controls {
                let key = format!("{prefix}{}", control.name());
                rows.push((key.clone(), depth, control));
                if let Control::Slot(..) = control
                    && let Some(Value::String(name)) = gallery.inspected_property(&key, cx)
                    && let Some(child) = component::<C>(&name)
                {
                    visit(
                        gallery,
                        cx,
                        child,
                        &format!("{key}/{name}/"),
                        depth + 1,
                        rows,
                    );
                }
            }
        }
        let mut rows = Vec::new();
        visit(self, cx, self.story.definition, "", 0, &mut rows);
        rows
    }

    pub fn text(&self, key: &str) -> String {
        match self.story.property(key) {
            Some(Value::String(text)) => text,
            _ => String::new(),
        }
    }

    pub fn number(&self, key: &str) -> i32 {
        let props = &self.story.props;
        let fields = props.fields.borrow();
        let field = &fields[props.key(key).as_ref()];
        let Control::Number(_, default, min, max) = *field.control else {
            panic!("Expected a number")
        };
        // Keep incomplete edits in the inspector while rendering a valid value.
        field
            .value
            .as_str()
            .and_then(|s| s.parse().ok())
            .unwrap_or(default)
            .clamp(min, max)
    }

    /// True when this story is being rendered as a slot in another story.
    pub fn nested(&self) -> bool {
        !self.story.props.prefix.is_empty()
    }

    pub fn slot(
        &self,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let props = &self.story.props;
        let name = {
            let fields = props.fields.borrow();
            let field = fields.get(props.key(key).as_ref())?;
            let Control::Slot(_, names, _) = *field.control else {
                return None;
            };
            names[field.control.index(&field.value)?]
        };
        let definition = component::<C>(name)?;
        let path = format!("{key}/{name}");
        let child = self
            .story
            .slots
            .borrow_mut()
            .entry(path.clone())
            .or_insert_with(|| {
                let child = cx.new(|cx| {
                    let mut child = Self::for_story(definition, 0, self.theme.dark, cx);
                    child.story.props = Properties {
                        prefix: format!("{}{path}/", props.prefix),
                        fields: props.fields.clone(),
                    };
                    child
                });
                cx.observe(&child, move |parent, child, cx| {
                    if !Rc::ptr_eq(
                        &parent.story.props.fields,
                        &child.read(cx).story.props.fields,
                    ) {
                        return;
                    }
                    let actions =
                        child.update(cx, |child, _| std::mem::take(&mut child.story.actions));
                    for action in actions.into_iter().rev() {
                        parent.story.log(format!("{key} / {name} / {action}"));
                    }
                    cx.notify();
                })
                .detach();
                child
            })
            .clone();
        let id = SharedString::from(child.read(cx).story.props.prefix.clone());
        let element = child.update(cx, |child, cx| {
            child.theme = self.theme;
            window.with_element_namespace(id.clone(), |window| {
                (child.story.renderer())(child, window, cx)
            })
        });
        Some(
            div()
                .id(id.clone())
                .flex_none()
                .max_w_full()
                .debug_selector(move || format!("slot-{}", id.trim_end_matches('/')))
                .child(element)
                .into_any_element(),
        )
    }
}
