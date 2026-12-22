use crate::{
    WorkspaceScreen,
    models::{fields::Schema, inspector::Document},
};
use components::{Icon, Theme};
use gpui::{AnyElement, Context, Hsla, Window};
use serde_json::Value;
use std::{collections::HashMap, sync::Arc};

type Name = &'static str;
pub type EntityRenderer =
    fn(&WorkspaceScreen, Name, &mut Window, &mut Context<WorkspaceScreen>) -> AnyElement;
pub type SidebarRenderer =
    fn(&WorkspaceScreen, Name, &mut Window, &mut Context<WorkspaceScreen>) -> Option<AnyElement>;

/// A package supplies its own presentation inside the shared entity panel.
pub struct CustomType {
    pub package: Name,
    pub id: Name,
    pub schema: Schema,
    pub icon: Icon,
    pub view: Name,
    pub operations: &'static [Name],
    pub brief_changed: fn(&mut crate::models::inspector::Inspector, Name),
    pub render: EntityRenderer,
    /// Optional controls and relationships contributed to the active inspector.
    pub sidebar: Option<SidebarRenderer>,
}

/// Immutable definitions and original field values shared by the branches of one workspace.
#[derive(Clone, Default)]
pub struct Catalog {
    pub entries: &'static [Name],
    pub(crate) documents: &'static [Document],
    schemas: &'static [Schema],
    custom_types: &'static [CustomType],
    index: Arc<Index>,
}

#[derive(Default)]
struct Index {
    documents: HashMap<Name, Document>,
    paths: HashMap<Name, Name>,
    parents: HashMap<Name, Name>,
    values: HashMap<Name, Value>,
}

impl Catalog {
    pub fn new(
        entries: &'static [Name],
        documents: &'static [Document],
        schemas: &'static [Schema],
        values: impl IntoIterator<Item = (Name, Value)>,
    ) -> Self {
        let mut index = Index {
            documents: documents.iter().map(|&doc| (doc.name, doc)).collect(),
            values: values.into_iter().collect(),
            ..Index::default()
        };
        let paths: HashMap<_, _> = entries
            .iter()
            .map(|&p| (p.trim_end_matches('/'), p))
            .collect();
        for &path in entries {
            let key = index.key(path);
            index.paths.insert(key, path);
            if path != "brief.md" {
                let parent = path
                    .trim_end_matches('/')
                    .rsplit_once('/')
                    .map_or("brief.md", |(p, _)| p);
                if let Some(&parent) = paths.get(parent) {
                    index.parents.insert(path, parent);
                }
            }
        }
        Self {
            entries,
            documents,
            schemas,
            custom_types: &[],
            index: Arc::new(index),
        }
    }

    pub fn with_custom_types(mut self, types: &'static [CustomType]) -> Self {
        self.custom_types = types;
        self
    }

    pub fn custom_type(&self, kind: &str) -> Option<&'static CustomType> {
        self.custom_types.iter().find(|ty| ty.schema.name == kind)
    }

    pub fn icon(&self, kind: &str, theme: Theme) -> (Icon, Hsla) {
        match self.custom_type(kind) {
            Some(ty) => (ty.icon, theme.blue()),
            None => kind_icon(kind, theme),
        }
    }

    /// Path-qualified documents can share a display name with any other entry.
    pub fn key(&self, path: Name) -> Name {
        self.index.key(path)
    }

    pub fn path(&self, key: Name) -> Option<Name> {
        self.index.paths.get(key).copied()
    }

    pub fn document(&self, name: Name) -> Document {
        self.index.documents.get(name).copied().unwrap_or(Document {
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
            .or_else(|| self.custom_type(kind).map(|ty| &ty.schema))
            .unwrap_or(&Schema {
                name: "",
                fields: &[],
                children: &[],
            })
    }

    pub(crate) fn values(&self, name: Name) -> Option<&Value> {
        self.index.values.get(name)
    }

    pub fn parent(&self, path: Name) -> Option<Name> {
        self.index.parents.get(path).copied()
    }

    pub fn members(&self, path: Name, field: Name) -> impl Iterator<Item = Name> {
        self.entries.iter().copied().filter(move |&entry| {
            self.parent(entry) == Some(path) && self.document(self.key(entry)).child_field == field
        })
    }
}

impl Index {
    fn key(&self, path: Name) -> Name {
        if self.documents.contains_key(path) {
            path
        } else {
            file_name(path)
        }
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
