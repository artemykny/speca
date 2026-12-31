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

    fn initial_version(self, target: Document, outdated: bool) -> Option<u32> {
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
        Some(target.version)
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
}

#[derive(Default)]
struct Changes {
    // Both copies store differences from the original catalog.
    editor: Edits,
    saved: Edits,
    revision: u32,
}

#[derive(Default)]
pub struct Inspector {
    catalog: Catalog,
    autonomy: HashMap<Name, usize>,
    changes: HashMap<Name, Changes>,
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
            catalog,
            ..Self::default()
        }
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub(crate) fn has_edits(&self) -> bool {
        self.changes
            .values()
            .any(|change| !change.editor.is_empty() || !change.saved.is_empty())
    }

    pub(crate) fn unsaved(&self, file: Name) -> bool {
        self.changes
            .iter()
            .any(|(&name, c)| self.catalog.file_key(name) == file && c.editor != c.saved)
    }

    pub(crate) fn save(&mut self, name: Name) {
        let file = self.catalog.file_key(name);
        for (&key, changes) in &mut self.changes {
            if self.catalog.file_key(key) == file {
                changes.saved.clone_from(&changes.editor);
            }
        }
    }

    pub(crate) fn discard_edits(&mut self) {
        self.changes.clear();
    }

    pub fn set_autonomy(&mut self, source: Name, selected: usize) {
        if self.catalog.document(source).external_source.is_none() {
            self.autonomy.insert(source, selected);
        }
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
        let revision = self.changes.get(name).map_or(0, |c| c.revision);
        if group == Group::Content {
            // Keep one working revision until a dependency records it.
            let version = self.catalog.document(name).version + revision;
            if revision == 0
                || self
                    .changes
                    .values()
                    .any(|c| c.editor.dependencies.get(name) == Some(&Some(version)))
            {
                self.changes.entry(name).or_default().revision += 1;
            }
        }
        self.changes
            .entry(name)
            .or_default()
            .editor
            .fields
            .insert(key, value);
    }

    pub fn revert(&mut self, name: Name, group: Group, field: Name) {
        if let Some(changes) = self.changes.get_mut(name) {
            changes.editor.fields.remove(&(group, field));
        }
    }

    fn current(&self, mut doc: Document) -> Document {
        if let Some(changes) = self.changes.get(doc.name)
            && changes
                .editor
                .fields
                .keys()
                .any(|(group, _)| *group == Group::Content)
        {
            doc.version += changes.revision;
        }
        doc
    }

    pub fn add(&mut self, source: Name, target: Document) {
        self.set_dependency(source, target.name, Some(target.version));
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
        if version == document.initial_version(self.catalog.document(target), true) {
            dependencies.remove(target);
        } else {
            dependencies.insert(target, version);
        }
    }

    pub fn details(&self, name: Name, outdated: bool) -> Details {
        let active = self.catalog.document(name);
        let reference = |source: Document, target: Document| {
            self.changes
                .get(source.name)
                .and_then(|c| c.editor.dependencies.get(target.name))
                .copied()
                .unwrap_or_else(|| source.initial_version(target, outdated))
        };

        let mut available = Vec::new();
        let mut depends_on = Vec::new();
        let mut changed = false;
        let mut outdated_reason = None;
        for target in active.candidates().map(|name| self.catalog.document(name)) {
            let recorded = reference(active, target);
            changed |= recorded != active.initial_version(target, outdated);
            let target = self.current(target);
            if let Some(version) = recorded {
                depends_on.push((target, version));
                if version != target.version {
                    outdated_reason = Some(format!(
                        "{} changed from @{version:04x} to @{:04x}.",
                        target.name, target.version
                    ));
                }
            } else {
                available.push(target);
            }
        }
        if outdated_reason.is_none() {
            outdated_reason = if changed {
                Some("Dependencies have changed since the last refresh.".into())
            } else if self.changes.get(name).is_some_and(|changes| {
                changes
                    .editor
                    .fields
                    .keys()
                    .any(|(group, _)| *group == Group::Brief)
            }) {
                Some("The brief has changed since the last refresh.".into())
            } else {
                None
            };
        }
        // Derive reverse references from the same edits when switching tabs.
        let used_by = self
            .catalog
            .documents
            .iter()
            .filter(|source| source.external_source.is_none())
            .filter_map(|&source| {
                reference(source, active).map(|version| (self.current(source), version))
            })
            .collect();
        Details {
            document: self.current(active),
            autonomy: self.autonomy.get(name).copied().unwrap_or_default(),
            depends_on,
            used_by,
            available,
            outdated_reason,
        }
    }
}

#[cfg(test)]
mod tests;
