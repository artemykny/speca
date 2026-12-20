use crate::models::{fields::Schema, inspector::Document};
use components::{Icon, Theme};
use gpui::Hsla;
use serde_json::Value;
use std::{collections::HashMap, rc::Rc};

type Name = &'static str;

/// Immutable definitions and original field values shared by the branches of one workspace.
#[derive(Clone, Default)]
pub struct Catalog {
    pub entries: &'static [Name],
    pub(crate) documents: &'static [Document],
    schemas: &'static [Schema],
    values: Rc<HashMap<Name, Value>>,
}

impl Catalog {
    pub fn new(
        entries: &'static [Name],
        documents: &'static [Document],
        schemas: &'static [Schema],
        values: impl IntoIterator<Item = (Name, Value)>,
    ) -> Self {
        Self {
            entries,
            documents,
            schemas,
            values: Rc::new(values.into_iter().collect()),
        }
    }

    pub fn document(&self, name: Name) -> Document {
        self.documents
            .iter()
            .find(|doc| doc.name == name)
            .copied()
            .unwrap_or(Document {
                name,
                kind: "Unknown",
                ..Document::default()
            })
    }

    pub fn kind(&self, name: Name) -> Name {
        self.document(name).kind
    }

    pub fn schema(&self, kind: &str) -> &'static Schema {
        self.schemas
            .iter()
            .find(|schema| schema.name == kind)
            .unwrap_or(&Schema {
                name: "",
                fields: &[],
                children: &[],
            })
    }

    pub(crate) fn values(&self, name: Name) -> Option<&Value> {
        self.values.get(name)
    }

    pub fn parent(&self, path: Name) -> Option<Name> {
        if path == "brief.md" {
            return None;
        }
        let Some((parent, _)) = path.trim_end_matches('/').rsplit_once('/') else {
            return self.entries.contains(&"brief.md").then_some("brief.md");
        };
        self.entries
            .iter()
            .copied()
            .find(|entry| entry.trim_end_matches('/') == parent)
    }

    pub fn members(&self, path: Name, field: Name) -> impl Iterator<Item = Name> {
        self.entries.iter().copied().filter(move |&entry| {
            self.parent(entry) == Some(path) && self.document(file_name(entry)).child_field == field
        })
    }
}

pub fn file_name(path: &'static str) -> &'static str {
    path.trim_end_matches('/').rsplit('/').next().unwrap()
}

pub fn kind_icon(kind: &str, t: Theme) -> (Icon, Hsla) {
    match kind {
        "Folder" => (Icon::Folder, t.muted_foreground),
        "Entity type" => (Icon::Tag, t.chart[3]),
        "Screen" | "Component" => (Icon::Layers, t.chart[3]),
        "Design rule" => (Icon::CheckCircle, t.chart[3]),
        "Brief" | "Specification" => (Icon::FileText, t.muted_foreground),
        _ => (Icon::Box, t.chart[2]),
    }
}
