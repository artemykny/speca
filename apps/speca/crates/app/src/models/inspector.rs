pub(crate) mod children;
pub(crate) mod propagation;
pub mod refresh;
pub mod types;

use std::collections::HashMap;

use crate::entities::Catalog;
use serde_json::Value;

type Name = &'static str;

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum Group {
    Brief,
    Content,
}

#[derive(Clone, Copy, Default)]
pub struct Document {
    pub name: Name,
    /// Declarations can share one source file and save together.
    pub file: Option<Name>,
    pub kind: Name,
    pub version: u32,
    /// The integration supplies the origin for read-only, external entities.
    pub external_source: Option<Name>,
    pub child_field: Name,
    pub dependencies: &'static [Name],
    pub choices: &'static [Name],
    pub recorded_versions: &'static [(Name, u32)],
}

impl Document {
    pub const fn in_field(mut self, field: Name) -> Self {
        self.child_field = field;
        self
    }

    pub const fn choices(mut self, names: &'static [Name]) -> Self {
        self.choices = names;
        self
    }

    pub const fn recorded_versions(mut self, versions: &'static [(Name, u32)]) -> Self {
        self.recorded_versions = versions;
        self
    }

    fn candidates(self) -> impl Iterator<Item = Name> {
        self.dependencies
            .iter()
            .filter(move |name| !self.choices.contains(name))
            .chain(self.choices)
            .copied()
    }

    fn initial_version(self, catalog: &Catalog, target: Document, outdated: bool) -> Option<u32> {
        if !self.dependencies.contains(&target.name) {
            return None;
        }
        if outdated
            && let Some((_, version)) = self
                .recorded_versions
                .iter()
                .find(|(name, _)| *name == target.name)
        {
            return Some(*version);
        }
        Some(
            catalog
                .reference_field(self.name, target.name)
                .map_or(target.version, |field| {
                    catalog.field_version(target.name, field)
                }),
        )
    }
}

#[derive(Clone, Default, PartialEq)]
struct Edits {
    fields: HashMap<(Group, Name), Value>,
    dependencies: HashMap<Name, Option<u32>>,
}

impl Edits {
    fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.dependencies.is_empty()
    }

    fn brief(&self) -> HashMap<(Group, Name), Value> {
        self.fields
            .iter()
            .filter(|((group, _), _)| *group == Group::Brief)
            .map(|(&key, value)| (key, value.clone()))
            .collect()
    }
}

#[derive(Clone, Default)]
struct Changes {
    // Both copies store differences from the original catalog.
    editor: Edits,
    saved: Edits,
    revision: u32,
    // Each content field keeps the working revision in which it last changed.
    field_revisions: HashMap<Name, u32>,
    baseline: Edits,
    // An in-flight refresh can still approve the revision it read.
    pinned: bool,
}

#[derive(Clone, Default)]
pub struct Inspector {
    catalog: Catalog,
    original_catalog: Catalog,
    autonomy: HashMap<Name, usize>,
    changes: HashMap<Name, Changes>,
    pub(crate) refreshes: std::collections::BTreeMap<Name, refresh::Refresh>,
    pub(crate) propagation: propagation::Propagation,
}

pub struct Details {
    pub document: Document,
    pub autonomy: usize,
    pub depends_on: Vec<(Document, u32)>,
    pub used_by: Vec<(Document, u32)>,
    pub available: Vec<Document>,
    pub outdated_reason: Option<String>,
}

impl Inspector {
    pub fn new(catalog: Catalog) -> Self {
        Self {
            original_catalog: catalog.clone(),
            catalog,
            ..Self::default()
        }
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub(crate) fn original_catalog(&self) -> &Catalog {
        &self.original_catalog
    }

    pub(crate) fn has_edits(&self) -> bool {
        !std::sync::Arc::ptr_eq(&self.catalog.library, &self.original_catalog.library)
            || self
                .changes
                .values()
                .any(|change| !change.editor.is_empty() || !change.saved.is_empty())
    }

    pub(crate) fn unsaved(&self, file: Name) -> bool {
        self.changes
            .iter()
            .any(|(&name, c)| self.catalog.file_key(name) == file && c.editor != c.saved)
    }

    pub fn save(&mut self, name: Name) {
        let file = self.catalog.file_key(name);
        for (&key, changes) in &mut self.changes {
            if self.catalog.file_key(key) == file {
                changes.saved.clone_from(&changes.editor);
            }
        }
        self.update_conflict(file);
    }

    pub(crate) fn discard_edits(&mut self) {
        self.catalog = self.original_catalog.clone();
        self.changes.clear();
        self.refreshes.clear();
        self.propagation = Default::default();
    }

    pub fn set_autonomy(&mut self, source: Name, selected: usize) {
        if self.catalog.document(source).external_source.is_none() {
            self.autonomy.insert(source, selected);
        }
    }

    pub(crate) fn independent(&self, name: Name) -> bool {
        match self.autonomy.get(name) {
            Some(2) => true,
            Some(1) => false,
            _ => self.inherited_independence(name),
        }
    }

    pub(crate) fn inherited_independence(&self, name: Name) -> bool {
        self.catalog
            .path(name)
            .and_then(|path| self.catalog.parent(path))
            .is_some_and(|parent| self.independent(self.catalog.key(parent)))
    }

    pub fn changed(&self, name: Name, group: Group, field: Name) -> Option<&Value> {
        self.changes.get(name)?.editor.fields.get(&(group, field))
    }

    fn original(&self, name: Name, group: Group, field: Name) -> Option<&Value> {
        self.catalog.values(name)?.get(group.label())?.get(field)
    }

    pub fn saved_value(&self, name: Name, group: Group, field: Name) -> Option<&Value> {
        self.changes
            .get(name)
            .and_then(|c| c.saved.fields.get(&(group, field)))
            .or_else(|| self.original(name, group, field))
    }

    pub fn value(&self, name: Name, group: Group, field: Name) -> Option<&Value> {
        self.changed(name, group, field)
            .or_else(|| self.original(name, group, field))
    }

    pub fn change(&mut self, name: Name, group: Group, field: Name, value: Value) {
        if self.catalog.document(name).external_source.is_some() {
            return;
        }
        if self.original(name, group, field) == Some(&value) {
            self.revert(name, group, field);
            return;
        }
        let key = (group, field);
        if self.changed(name, group, field) == Some(&value) {
            return;
        }
        let change = self.changes.entry(name).or_default();
        if group == Group::Content {
            // Keep one working revision until a dependency records it.
            if change.revision == 0 || change.pinned {
                change.revision += 1;
                change.pinned = false;
            }
            change.field_revisions.insert(field, change.revision);
        }
        change.editor.fields.insert(key, value);
    }

    pub fn revert(&mut self, name: Name, group: Group, field: Name) {
        if let Some(changes) = self.changes.get_mut(name) {
            changes.editor.fields.remove(&(group, field));
            if group == Group::Content {
                changes.field_revisions.remove(field);
            }
        }
    }

    fn current(&self, mut doc: Document) -> Document {
        if let Some(changes) = self.changes.get(doc.name)
            && !changes.field_revisions.is_empty()
        {
            doc.version += changes.revision;
        }
        doc
    }

    pub(crate) fn dependency_version(&self, owner: Name, target: Document) -> u32 {
        let Some(field) = self.catalog.reference_field(owner, target.name) else {
            return target.version;
        };
        self.catalog.field_version(target.name, field)
            + self
                .changes
                .get(target.name)
                .and_then(|c| c.field_revisions.get(field))
                .copied()
                .unwrap_or_default()
    }

    pub fn add(&mut self, source: Name, target: Document) {
        let version = self.dependency_version(source, target);
        self.set_dependency(source, target.name, Some(version));
        if let Some(change) = self.changes.get_mut(target.name) {
            change.pinned = true;
        }
    }

    pub fn remove(&mut self, source: Name, target: Name) {
        self.set_dependency(source, target, None);
    }

    fn set_dependency(&mut self, source: Name, target: Name, version: Option<u32>) {
        let document = self.catalog.document(source);
        if document.external_source.is_some() {
            return;
        }
        let dependencies = &mut self.changes.entry(source).or_default().editor.dependencies;
        if version == document.initial_version(&self.catalog, self.catalog.document(target), true) {
            dependencies.remove(target);
        } else {
            dependencies.insert(target, version);
        }
    }

    fn reference(&self, source: Document, target: Document, outdated: bool) -> Option<u32> {
        self.changes
            .get(source.name)
            .and_then(|c| c.editor.dependencies.get(target.name))
            .copied()
            .unwrap_or_else(|| source.initial_version(&self.catalog, target, outdated))
    }

    fn candidates(&self, doc: Document) -> Vec<Name> {
        let mut names: Vec<_> = doc.candidates().collect();
        if let Some(changes) = self.changes.get(doc.name) {
            for &target in changes.editor.dependencies.keys() {
                if !names.contains(&target) {
                    names.push(target);
                }
            }
        }
        names
    }

    pub(crate) fn inputs(&self, name: Name, outdated: bool) -> Details {
        let active = self.catalog.document(name);

        let mut available = Vec::new();
        let mut depends_on = Vec::new();
        let mut outdated_reason = None;
        let mut changed = false;
        for key in self.candidates(active) {
            let target = self.catalog.document(key);
            let recorded = self.reference(active, target, outdated);
            let baseline = self
                .changes
                .get(name)
                .and_then(|c| c.baseline.dependencies.get(target.name))
                .copied()
                .unwrap_or_else(|| active.initial_version(&self.catalog, target, outdated));
            changed |= recorded != baseline;
            let target = self.current(target);
            if let Some(version) = recorded {
                depends_on.push((target, version));
                let current = self.dependency_version(name, target);
                if version != current {
                    outdated_reason = Some(format!(
                        "{} changed from @{version:04x} to @{current:04x}.",
                        self.catalog.dependency_label(name, target.name)
                    ));
                }
            } else if target.kind != "Unknown" {
                available.push(target);
            }
        }
        if outdated_reason.is_none()
            && let Some(changes) = self.changes.get(name)
        {
            outdated_reason = if changed {
                Some("Dependencies have changed since the last refresh.".into())
            } else if changes.editor.brief() != changes.baseline.fields {
                Some("The brief has changed since the last refresh.".into())
            } else {
                None
            };
        }
        if outdated_reason.is_none() && self.refreshes.get(name).is_some_and(|r| r.has_feedback()) {
            outdated_reason = Some("Feedback is awaiting refresh.".into());
        }
        Details {
            document: self.current(active),
            autonomy: self.autonomy.get(name).copied().unwrap_or_default(),
            depends_on,
            used_by: Vec::new(),
            available,
            outdated_reason,
        }
    }

    pub fn details(&self, name: Name, outdated: bool) -> Details {
        let mut details = self.inputs(name, outdated);
        let active = self.catalog.document(name);
        // Derive reverse references from the same edits when switching tabs.
        details.used_by = self
            .catalog
            .documents
            .iter()
            .filter(|source| source.external_source.is_none())
            .filter_map(|&source| {
                self.reference(source, active, outdated)
                    .map(|version| (self.current(source), version))
            })
            .collect();
        details
    }
}

#[cfg(test)]
mod tests;
