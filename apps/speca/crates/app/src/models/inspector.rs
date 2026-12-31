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

#[derive(Default)]
struct Changes {
    fields: HashMap<(Group, Name), Value>,
    revision: u32,
}

#[derive(Default)]
pub struct Inspector {
    catalog: Catalog,
    autonomy: HashMap<Name, usize>,
    edits: HashMap<(Name, Name), Option<u32>>,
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
            .any(|change| !change.fields.is_empty())
            || self.edits.iter().any(|(&(source, target), &version)| {
                let source = self.catalog.document(source);
                source.initial_version(self.catalog.document(target), true) != version
            })
    }

    pub(crate) fn discard_edits(&mut self) {
        self.changes.clear();
        self.edits.clear();
    }

    pub fn set_autonomy(&mut self, source: Name, selected: usize) {
        if self.catalog.document(source).external_source.is_none() {
            self.autonomy.insert(source, selected);
        }
    }

    pub fn changed(&self, name: Name, group: Group, field: Name) -> Option<&Value> {
        self.changes.get(name)?.fields.get(&(group, field))
    }

    pub fn value(&self, name: Name, group: Group, field: Name) -> Option<&Value> {
        self.changed(name, group, field)
            .or_else(|| self.catalog.values(name)?.get(group.label())?.get(field))
    }

    pub fn change(&mut self, name: Name, group: Group, field: Name, value: Value) {
        if self.catalog.document(name).external_source.is_some() {
            return;
        }
        let changes = self.changes.entry(name).or_default();
        let key = (group, field);
        if changes.fields.get(&key) == Some(&value) {
            return;
        }
        if group == Group::Content {
            // Keep one working revision until a dependency records it.
            let version = self.catalog.document(name).version + changes.revision;
            if changes.revision == 0
                || self
                    .edits
                    .iter()
                    .any(|(&(_, target), &recorded)| target == name && recorded == Some(version))
            {
                changes.revision += 1;
            }
        }
        changes.fields.insert(key, value);
    }

    pub fn revert(&mut self, name: Name, group: Group, field: Name) {
        if let Some(changes) = self.changes.get_mut(name) {
            changes.fields.remove(&(group, field));
        }
    }

    fn current(&self, mut doc: Document) -> Document {
        if let Some(changes) = self.changes.get(doc.name)
            && changes
                .fields
                .keys()
                .any(|(group, _)| *group == Group::Content)
        {
            doc.version += changes.revision;
        }
        doc
    }

    pub fn add(&mut self, source: Name, target: Document) {
        if self.catalog.document(source).external_source.is_some() {
            return;
        }
        self.edits
            .insert((source, target.name), Some(target.version));
    }

    pub fn remove(&mut self, source: Name, target: Name) {
        if self.catalog.document(source).external_source.is_some() {
            return;
        }
        self.edits.insert((source, target), None);
    }

    pub fn details(&self, name: Name, outdated: bool) -> Details {
        let active = self.catalog.document(name);
        let reference = |source: Document, target: Document| {
            self.edits
                .get(&(source.name, target.name))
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
