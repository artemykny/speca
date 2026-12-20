use super::inspector::{Group, Inspector};
use crate::entities::{Catalog, file_name};
use serde_json::Value;

impl Group {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Brief => "Brief",
            Self::Content => "Content",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Kind {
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
    pub(crate) fn label(self) -> String {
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

    pub(crate) fn options(self, catalog: &Catalog) -> Vec<&'static str> {
        match self {
            Self::Choice(options) => options.to_vec(),
            Self::Entity(kind) => catalog
                .entries
                .iter()
                .map(|&path| file_name(path))
                .filter(|&name| catalog.kind(name) == kind)
                .collect(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn is_block(self) -> bool {
        matches!(self, Self::Markdown | Self::Array(_) | Self::Map(_))
    }

    fn problem(self, value: &Value, catalog: &Catalog) -> Option<&'static str> {
        match self {
            Self::Choice(_) | Self::Entity(_) => {
                let current = value.as_str().unwrap_or_default();
                if self.options(catalog).contains(&current) {
                    return None;
                }
                Some(if matches!(self, Self::Entity(_)) {
                    "This entity is no longer available."
                } else {
                    "This option is no longer available."
                })
            }
            Self::Array(item) if let Some(items) = value.as_array() => {
                items.iter().find_map(|value| item.problem(value, catalog))
            }
            Self::Map(item) if let Some(items) = value.as_object() => items
                .values()
                .find_map(|value| item.problem(value, catalog)),
            Self::Text | Self::Markdown if value.is_string() => None,
            Self::Number if value.is_number() => None,
            Self::Boolean if value.is_boolean() => None,
            _ => Some("The value does not match the field type."),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Field {
    pub group: Group,
    pub name: &'static str,
    pub kind: Kind,
    pub optional: bool,
}

impl Field {
    pub const fn new(group: Group, name: &'static str, kind: Kind) -> Self {
        Self {
            group,
            name,
            kind,
            optional: false,
        }
    }

    pub const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub(crate) fn problem(self, value: Option<&Value>, catalog: &Catalog) -> Option<&'static str> {
        match value {
            None if self.optional => Some("Set a value or mark this field empty."),
            Some(Value::Null) if self.optional => None,
            None | Some(Value::Null) => Some("A value is required."),
            Some(value) => self.kind.problem(value, catalog),
        }
    }
}

pub struct ChildField {
    pub name: &'static str,
    pub kind: Option<&'static str>,
}

pub struct Schema {
    pub name: &'static str,
    pub fields: &'static [Field],
    pub children: &'static [ChildField],
}

pub fn values(name: &'static str, model: &Inspector) -> Vec<(Field, Option<Value>)> {
    let catalog = model.catalog();
    let source = catalog.values(name);
    catalog
        .schema(catalog.kind(name))
        .fields
        .iter()
        .map(|&field| {
            let changed = model.changed(name, field.group, field.name);
            let value = changed.or_else(|| source?.get(field.group.label())?.get(field.name));
            (field, value.cloned())
        })
        .collect()
}

pub fn first_problem(fields: &[(Field, Option<Value>)], catalog: &Catalog) -> Option<String> {
    fields.iter().find_map(|(field, value)| {
        let reason = field.problem(value.as_ref(), catalog)?;
        Some(format!(
            "{} / {}. {reason}",
            field.group.label(),
            field.name
        ))
    })
}

#[cfg(test)]
mod tests;
