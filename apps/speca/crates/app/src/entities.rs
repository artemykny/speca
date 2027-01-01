use crate::{
    WorkspaceScreen,
    models::{
        fields::Schema,
        inspector::{Document, Inspector},
    },
};
use components::{Icon, Theme};
use gpui::{AnyElement, Context, HighlightStyle, Hsla, SharedString, Window};
use serde_json::Value;
use std::{collections::HashMap, ops::Range, sync::Arc};

type Name = &'static str;
pub type EntityRenderer =
    fn(&WorkspaceScreen, Name, &mut Window, &mut Context<WorkspaceScreen>) -> AnyElement;
pub type PackageRenderer = fn(
    &WorkspaceScreen,
    Name,
    Option<usize>,
    crate::views::entity_view::ReviewMode,
    &mut Window,
    &mut Context<WorkspaceScreen>,
) -> gpui::Div;
pub type SidebarRenderer =
    fn(&WorkspaceScreen, Name, &mut Window, &mut Context<WorkspaceScreen>) -> Option<AnyElement>;

/// An entity can own a whole file or a declaration within one.
#[derive(Clone)]
pub struct SourceSnapshot {
    pub file: Name,
    pub first_line: usize,
    pub text: String,
}

pub type SourceHighlighter = fn(&str, Theme) -> Vec<(Range<usize>, HighlightStyle)>;

pub struct SourceView {
    pub snapshot: fn(&Inspector, Name) -> SourceSnapshot,
    pub highlight: SourceHighlighter,
    /// Validate the complete edit before updating the file and its declarations.
    pub save: fn(&mut Inspector, Name, &str) -> Result<(), Name>,
}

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
    pub source: Option<SourceView>,
    pub review_package: Option<PackageRenderer>,
    /// Optional controls and relationships contributed to the active inspector.
    pub sidebar: Option<SidebarRenderer>,
}

/// Branches share the initial catalog until an edit changes their hierarchy.
#[derive(Clone, Default)]
pub struct Catalog {
    /// Workspace paths in display order. External entities have a separate hierarchy.
    pub entries: Arc<[Name]>,
    pub(crate) documents: Arc<[Document]>,
    schemas: &'static [Schema],
    custom_types: &'static [CustomType],
    index: Arc<Index>,
}

#[derive(Clone, Default)]
struct Index {
    documents: HashMap<Name, Document>,
    external: Vec<Name>,
    paths: HashMap<Name, Name>,
    parents: HashMap<Name, Name>,
    children: HashMap<Name, Vec<Name>>,
    values: HashMap<Name, Value>,
    labels: HashMap<Name, SharedString>,
    field_targets: HashMap<(Name, Name), Name>,
    field_versions: HashMap<(Name, Name), u32>,
    created: usize,
}

impl Catalog {
    pub fn new(
        entries: &[Name],
        documents: &[Document],
        schemas: &'static [Schema],
        values: impl IntoIterator<Item = (Name, Value)>,
    ) -> Self {
        let mut index = Index {
            documents: documents.iter().map(|&doc| (doc.name, doc)).collect(),
            values: values.into_iter().collect(),
            ..Index::default()
        };
        index.add_paths(entries.iter().copied(), Some("brief.md"));
        let external: Vec<_> = documents
            .iter()
            .filter(|doc| doc.external_source.is_some())
            .map(|doc| doc.name)
            .collect();
        index.add_paths(external.iter().copied(), None);
        index.external = external;
        Self {
            entries: entries.into(),
            documents: documents.into(),
            schemas,
            custom_types: &[],
            index: Arc::new(index),
        }
    }

    pub fn with_custom_types(mut self, types: &'static [CustomType]) -> Self {
        self.custom_types = types;
        self
    }

    pub fn with_field_references(
        mut self,
        owners: &[Name],
        target: Name,
        field: Name,
        version: u32,
    ) -> Self {
        let index = Arc::make_mut(&mut self.index);
        index.field_versions.insert((target, field), version);
        for &owner in owners {
            index.field_targets.insert((owner, target), field);
        }
        self
    }

    pub(crate) fn reference_field(&self, owner: Name, target: Name) -> Option<Name> {
        self.index.field_targets.get(&(owner, target)).copied()
    }

    pub(crate) fn field_version(&self, target: Name, field: Name) -> u32 {
        self.index.field_versions[&(target, field)]
    }

    pub(crate) fn dependency_label(&self, owner: Name, target: Name) -> SharedString {
        let label = self.label(target);
        match self.reference_field(owner, target) {
            Some(field) => format!("{label}.{field}").into(),
            None => label,
        }
    }

    /// Keep a file's declarations, metadata and tree position together when only
    /// part of a package can be published.
    pub(crate) fn with_files_from(
        &self,
        source: &Self,
        files: &std::collections::HashSet<Name>,
    ) -> Self {
        if files.is_empty() || Arc::ptr_eq(&self.index, &source.index) {
            return self.clone();
        }
        let included = |catalog: &Self, path| files.contains(catalog.file_key(catalog.key(path)));
        let mut paths: Vec<_> = self
            .entries
            .iter()
            .copied()
            .filter(|&p| !included(self, p))
            .collect();
        let mut at = 0;
        for &path in source.entries.iter() {
            if included(source, path) {
                paths.insert(at, path);
                at += 1;
            } else if let Some(position) = paths[at..].iter().position(|&p| p == path) {
                at += position + 1;
            }
        }
        let documents: Vec<_> = self
            .documents
            .iter()
            .filter(|doc| !included(self, doc.name))
            .chain(
                source
                    .documents
                    .iter()
                    .filter(|doc| included(source, doc.name)),
            )
            .copied()
            .collect();
        let values = documents.iter().filter_map(|doc| {
            let catalog = if included(source, doc.name) {
                source
            } else {
                self
            };
            Some((doc.name, catalog.values(doc.name)?.clone()))
        });
        let mut merged = Self::new(&paths, &documents, self.schemas, values)
            .with_custom_types(self.custom_types);
        // A package can replace its files while other entities have been moved
        // or created. Their stable handles no longer encode their parents.
        let index = Arc::make_mut(&mut merged.index);
        index.labels.clone_from(&self.index.labels);
        index.field_targets.clone_from(&self.index.field_targets);
        index.field_versions.clone_from(&self.index.field_versions);
        index.created = self.index.created;
        index.children.clear();
        for &path in paths.iter().chain(&index.external) {
            let parents = if included(source, path) {
                &source.index.parents
            } else {
                &self.index.parents
            };
            if let Some(&parent) = parents.get(path) {
                index.parents.insert(path, parent);
                index.children.entry(parent).or_default().push(path);
            } else {
                index.parents.remove(path);
            }
        }
        merged
    }

    pub fn custom_type(&self, kind: &str) -> Option<&'static CustomType> {
        self.custom_types.iter().find(|ty| ty.schema.name == kind)
    }

    pub(crate) fn source_view(&self, name: Name) -> Option<&'static SourceView> {
        self.custom_type(self.kind(name))?.source.as_ref()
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

    pub(crate) fn file_key(&self, name: Name) -> Name {
        self.document(name).file.unwrap_or(name)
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

    pub fn external_entries(&self) -> &[Name] {
        &self.index.external
    }

    pub fn children(&self, path: Name) -> impl Iterator<Item = Name> {
        self.index.children.get(path).into_iter().flatten().copied()
    }

    pub fn members(&self, path: Name, field: Name) -> impl Iterator<Item = Name> {
        self.children(path)
            .filter(move |&entry| self.document(self.key(entry)).child_field == field)
    }

    pub(crate) fn types(&self) -> impl Iterator<Item = Name> {
        self.schemas.iter().map(|schema| schema.name)
    }

    // Fixture paths remain stable handles for tabs, revisions and drafts. Derive
    // the visible path from the current parent chain and the editable labels.
    pub(crate) fn label(&self, path: Name) -> SharedString {
        self.index
            .labels
            .get(self.key(path))
            .cloned()
            .unwrap_or_else(|| file_name(path).into())
    }

    pub(crate) fn reference_label(&self, key: &str) -> SharedString {
        self.index
            .labels
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_owned().into())
    }

    pub(crate) fn ancestors(&self, path: Name) -> impl Iterator<Item = Name> {
        std::iter::successors(self.parent(path), |&p| self.parent(p))
            .take_while(|&p| p != "brief.md")
    }

    pub(crate) fn display_path(&self, path: Name) -> String {
        if path == "brief.md" {
            return "Workspace".into();
        }
        let mut parts: Vec<_> = std::iter::once(path)
            .chain(self.ancestors(path))
            .map(|p| self.label(p).to_string())
            .collect();
        parts.reverse();
        parts.join("/")
    }

    pub(crate) fn subtree(&self, path: Name) -> Vec<Name> {
        let mut paths = vec![path];
        for child in self.children(path) {
            paths.extend(self.subtree(child));
        }
        paths
    }

    pub(crate) fn rename(&mut self, path: Name, label: &str) {
        let key = self.key(path);
        Arc::make_mut(&mut self.index)
            .labels
            .insert(key, label.to_owned().into());
    }

    pub(crate) fn create(&mut self, parent: Name, field: Name, kind: Name, label: &str) -> Name {
        let index = Arc::make_mut(&mut self.index);
        let name = loop {
            let key = child_key(index.created);
            index.created += 1;
            if !index.documents.contains_key(key) {
                break key;
            }
        };
        let doc = Document {
            name,
            kind,
            child_field: field,
            version: 1,
            ..Document::default()
        };
        index.paths.insert(name, name);
        index.documents.insert(name, doc);
        index.labels.insert(name, label.to_owned().into());
        self.documents = self.documents.iter().copied().chain([doc]).collect();
        self.reparent(name, parent, field);
        name
    }

    pub(crate) fn reparent(&mut self, path: Name, parent: Name, field: Name) {
        let key = self.key(path);
        let moving = self.subtree(path);
        let mut entries: Vec<_> = self
            .entries
            .iter()
            .copied()
            .filter(|p| !moving.contains(p))
            .collect();
        let at = entries
            .iter()
            .rposition(|&p| p == parent || self.ancestors(p).any(|a| a == parent))
            .map_or(entries.len(), |i| i + 1);
        entries.splice(at..at, moving);
        self.entries = entries.into();
        let index = Arc::make_mut(&mut self.index);
        if let Some(old) = index.parents.insert(path, parent) {
            index.children.get_mut(old).unwrap().retain(|&p| p != path);
        }
        index.children.entry(parent).or_default().push(path);
        if let Some(doc) = index.documents.get_mut(key)
            && doc.child_field != field
        {
            doc.child_field = field;
            Arc::make_mut(&mut self.documents)
                .iter_mut()
                .find(|d| d.name == key)
                .unwrap()
                .child_field = field;
        }
    }

    pub(crate) fn remove_subtree(&mut self, paths: &[Name]) {
        let keys: std::collections::HashSet<_> = paths.iter().map(|&p| self.key(p)).collect();
        self.entries = self
            .entries
            .iter()
            .copied()
            .filter(|p| !paths.contains(p))
            .collect();
        self.documents = self
            .documents
            .iter()
            .copied()
            .filter(|d| !keys.contains(d.name))
            .collect();
        let index = Arc::make_mut(&mut self.index);
        for &path in paths {
            if let Some(parent) = index.parents.remove(path)
                && let Some(siblings) = index.children.get_mut(parent)
            {
                siblings.retain(|&p| p != path);
            }
            index.children.remove(path);
        }
        for key in keys {
            index.documents.remove(key);
            index.paths.remove(key);
            index.values.remove(key);
        }
    }
}

// The prototype uses static keys. Reuse the same opaque slots across branches
// and Storyboard resets. User-entered names belong to the branch's catalog.
fn child_key(slot: usize) -> Name {
    static KEYS: std::sync::Mutex<Vec<Name>> = std::sync::Mutex::new(Vec::new());
    let mut keys = KEYS.lock().unwrap();
    if slot == keys.len() {
        keys.push(format!("child-{slot}").leak());
    }
    keys[slot]
}

impl Index {
    fn add_paths(&mut self, paths: impl Iterator<Item = Name> + Clone, root: Option<Name>) {
        let by_name: HashMap<_, _> = paths
            .clone()
            .map(|p| (p.trim_end_matches('/'), p))
            .collect();
        for path in paths {
            self.paths.insert(self.key(path), path);
            let parent = path
                .trim_end_matches('/')
                .rsplit_once('/')
                .map(|(p, _)| p)
                .or(root);
            if Some(path) != root
                && let Some(&parent) = parent.and_then(|p| by_name.get(p))
            {
                self.parents.insert(path, parent);
                self.children.entry(parent).or_default().push(path);
            }
        }
    }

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
