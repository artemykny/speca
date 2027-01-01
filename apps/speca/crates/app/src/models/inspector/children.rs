use super::{Inspector, Name, Value};
use crate::{
    entities::Catalog,
    models::fields::{Field, Kind},
};
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Destination {
    pub parent: Name,
    pub field: Name,
}

#[derive(Clone, Copy)]
pub(crate) struct Reference {
    pub owner: Name,
    pub source: Option<Field>,
    pub target: Name,
    pub field: Option<Name>,
}

impl Catalog {
    fn ordinary_type(&self, kind: Name) -> bool {
        !matches!(kind, "Brief" | "Entity type" | "Entity type package")
            && self.types().any(|ty| ty == kind)
    }

    pub(crate) fn child_types(&self, dest: Destination) -> Vec<Name> {
        let kind = self.kind(self.key(dest.parent));
        if kind != "Brief"
            && (!self.ordinary_type(kind)
                || self.custom_entity(self.key(dest.parent)).is_some()
                || kind == "Folder" && !self.editable_child(dest.parent))
        {
            return vec![];
        }
        let Some(field) = self
            .schema(kind)
            .children
            .iter()
            .find(|f| f.name == dest.field)
        else {
            return vec![];
        };
        if field.named && self.members(dest.parent, dest.field).next().is_some() {
            return vec![];
        }
        self.types()
            .filter(|&ty| {
                self.ordinary_type(ty)
                    && match field.kind {
                        Some(required) => ty == required,
                        None => self.custom_type(ty).is_none(),
                    }
            })
            .collect()
    }

    pub(crate) fn collections(&self, path: Name) -> impl Iterator<Item = Destination> {
        self.schema(self.kind(self.key(path)))
            .children
            .iter()
            .map(move |field| Destination {
                parent: path,
                field: field.name,
            })
            .filter(|&dest| !self.child_types(dest).is_empty())
    }

    pub(crate) fn destinations(&self, path: Name) -> Vec<Destination> {
        let doc = self.document(self.key(path));
        self.entries
            .iter()
            .copied()
            .filter(|&p| p != path && !self.ancestors(p).any(|a| a == path))
            .flat_map(|p| self.collections(p))
            .filter(|&dest| {
                (Some(dest.parent) != self.parent(path) || dest.field != doc.child_field)
                    && self.child_types(dest).contains(&doc.kind)
            })
            .collect()
    }

    pub(crate) fn editable_child(&self, path: Name) -> bool {
        let doc = self.document(self.key(path));
        self.parent(path).is_some()
            && doc.external_source.is_none()
            && self.ordinary_type(doc.kind)
            && self.custom_entity(doc.name).is_none()
            && self.children(path).all(|child| self.editable_child(child))
    }

    pub(crate) fn name_error(
        &self,
        parent: Name,
        except: Option<Name>,
        label: &str,
    ) -> Option<Name> {
        if label.is_empty() {
            Some("Enter a name.")
        } else if label.contains('/') || matches!(label, "." | "..") {
            Some("Enter a name without a path.")
        } else if self
            .children(parent)
            .any(|p| Some(p) != except && self.label(p).as_ref() == label)
        {
            Some("This parent already has a child with that name.")
        } else {
            None
        }
    }
}

impl Inspector {
    pub(crate) fn create_child(&mut self, dest: Destination, kind: Name, label: &str) -> Name {
        let path = self.catalog.create(dest.parent, dest.field, kind, label);
        for target in [self.catalog.key(dest.parent), kind] {
            self.add(path, self.current(self.catalog.document(target)));
        }
        self.save(path);
        path
    }

    pub(crate) fn rename_child(&mut self, path: Name, label: &str) {
        self.catalog.rename(path, label);
    }

    pub(crate) fn move_error(&self, path: Name, dest: Destination) -> Option<String> {
        let catalog = &self.catalog;
        let key = catalog.key(path);
        let mut cycle = vec![key];
        if self.path_to(
            catalog.key(dest.parent),
            key,
            &mut cycle,
            &mut HashSet::new(),
        ) {
            let chain = cycle
                .iter()
                .enumerate()
                .map(|(i, &name)| {
                    if i > 1 {
                        catalog.dependency_label(cycle[i - 1], name)
                    } else {
                        catalog.label(name)
                    }
                    .to_string()
                })
                .collect::<Vec<_>>()
                .join(" → ");
            return Some(format!("Dependency cycle: {chain}"));
        }
        catalog
            .name_error(dest.parent, Some(path), &catalog.label(path))
            .map(String::from)
    }

    pub(crate) fn move_child(&mut self, path: Name, dest: Destination) -> bool {
        if !self.catalog.destinations(path).contains(&dest) || self.move_error(path, dest).is_some()
        {
            return false;
        }
        let key = self.catalog.key(path);
        let previous = self.catalog.parent(path).unwrap();
        if previous != dest.parent {
            self.remove(key, self.catalog.key(previous));
            self.add(
                key,
                self.current(self.catalog.document(self.catalog.key(dest.parent))),
            );
        }
        self.catalog.reparent(path, dest.parent, dest.field);
        true
    }

    // Only owners outside the subtree survive its deletion.
    pub(crate) fn incoming(&self, paths: &[Name]) -> Vec<Reference> {
        let keys: HashSet<_> = paths.iter().map(|&p| self.catalog.key(p)).collect();
        let mut references = Vec::new();
        for doc in self.catalog.documents.iter() {
            let owner = doc.name;
            if keys.contains(owner) || doc.external_source.is_some() {
                continue;
            }
            for target in self.dependencies(owner).filter(|k| keys.contains(k)) {
                references.push(Reference {
                    owner,
                    source: None,
                    target,
                    field: self.catalog.reference_field(owner, target),
                });
            }
            for &field in self.catalog.schema(doc.kind).fields {
                if matches!(field.kind, Kind::Entity(_))
                    && let Some(value) = self
                        .value(owner, field.group, field.name)
                        .and_then(Value::as_str)
                    && let Some(&target) = keys.get(value)
                {
                    references.push(Reference {
                        owner,
                        source: Some(field),
                        target,
                        field: None,
                    });
                }
            }
        }
        references
    }

    pub(crate) fn delete_child(&mut self, path: Name, keep: bool) {
        let paths = self.catalog.subtree(path);
        if !keep {
            for link in self.incoming(&paths) {
                if let Some(field) = link.source {
                    self.change(link.owner, field.group, field.name, Value::Null);
                } else {
                    self.remove(link.owner, link.target);
                }
            }
        }
        for &p in &paths {
            let key = self.catalog.key(p);
            self.changes.remove(key);
            self.autonomy.remove(key);
            self.refreshes.remove(key);
            self.propagation.remove_entity(key);
        }
        self.catalog.remove_subtree(&paths);
    }
}

#[cfg(test)]
mod tests;
