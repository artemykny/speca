use super::{ENTRIES, Group, Inspector, file_name};
use serde_json::Value;

impl Group {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Brief => "Brief",
            Self::Content => "Content",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Text,
    Markdown,
    Choice(&'static [&'static str]),
    Number,
    Boolean,
    Entity(&'static str),
    Array(&'static Kind),
    Map(&'static Kind),
}

impl Kind {
    pub(super) fn label(self) -> String {
        match self {
            Self::Text => "String".into(),
            Self::Markdown => "Markdown".into(),
            Self::Choice(_) => "Selection".into(),
            Self::Number => "Number".into(),
            Self::Boolean => "Boolean".into(),
            Self::Entity(kind) => format!("Entity · {kind}"),
            Self::Array(item) => format!("Array · {}", item.label()),
            Self::Map(item) => format!("Map · {}", item.label()),
        }
    }

    pub(super) fn options(self) -> Vec<&'static str> {
        match self {
            Self::Choice(options) => options.to_vec(),
            Self::Entity(kind) => ENTRIES
                .iter()
                .map(|&path| file_name(path))
                .filter(|&name| Inspector::kind(name) == kind)
                .collect(),
            _ => Vec::new(),
        }
    }

    pub(super) fn is_block(self) -> bool {
        matches!(self, Self::Markdown | Self::Array(_) | Self::Map(_))
    }

    fn problem(self, value: &Value) -> Option<&'static str> {
        match self {
            Self::Choice(_) | Self::Entity(_) => {
                let current = value.as_str().unwrap_or_default();
                if self.options().contains(&current) {
                    return None;
                }
                Some(if matches!(self, Self::Entity(_)) {
                    "This entity is no longer available."
                } else {
                    "This option is no longer available."
                })
            }
            Self::Array(item) if let Some(items) = value.as_array() => {
                items.iter().find_map(|value| item.problem(value))
            }
            Self::Map(item) if let Some(items) = value.as_object() => {
                items.values().find_map(|value| item.problem(value))
            }
            Self::Text | Self::Markdown if value.is_string() => None,
            Self::Number if value.is_number() => None,
            Self::Boolean if value.is_boolean() => None,
            _ => Some("The value does not match the field type."),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Field {
    pub group: Group,
    pub name: &'static str,
    pub kind: Kind,
    pub optional: bool,
}

impl Field {
    pub(super) const fn new(group: Group, name: &'static str, kind: Kind) -> Self {
        Self {
            group,
            name,
            kind,
            optional: false,
        }
    }

    pub(super) const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub(super) fn problem(self, value: Option<&Value>) -> Option<&'static str> {
        match value {
            None if self.optional => Some("Set a value or mark this field empty."),
            Some(Value::Null) if self.optional => None,
            None | Some(Value::Null) => Some("A value is required."),
            Some(value) => self.kind.problem(value),
        }
    }
}
