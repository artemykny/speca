use super::{Definition, Field, Group, Inspector, Kind, Name, Update};
use crate::models::inspector::Edits;
use std::collections::HashSet;

pub(crate) struct Blocker {
    pub path: Option<Name>,
    pub reason: String,
}

#[derive(Default)]
pub(crate) struct Review {
    pub changes: Vec<String>,
    pub blockers: Vec<Blocker>,
    affected: HashSet<Name>,
    pub references: usize,
    pub destructive: bool,
    pub invalid: bool,
    pub changed_types: Vec<Name>,
    migrations: Vec<Migration>,
    cleanup: Vec<(Name, Name)>,
}

enum Migration {
    Create(Name),
    Remove(Name),
    Field {
        key: Name,
        old: Field,
        to: Option<Name>,
    },
    Child {
        path: Name,
        to: Name,
    },
}

impl Review {
    pub(super) fn new(model: &Inspector, update: &Update) -> Self {
        let catalog = model.catalog();
        let library = &catalog.library;
        let mut review = Self::default();
        for error in &update.errors {
            review.block(None, error.clone());
        }
        let replacements = |name| update.packages.iter().find(|p| p.name == name);
        let retained = library
            .packages
            .iter()
            .filter(|p| replacements(p.name).is_none());
        let final_types: Vec<_> = retained
            .chain(&update.packages)
            .flat_map(|p| &p.types)
            .collect();
        let mut added = HashSet::new();
        for package in &update.packages {
            if package.types.is_empty() {
                review.block(None, format!("{} needs at least one type.", package.name));
            }
            let previous = library.package(package.name);
            if previous.is_none() {
                let names = package
                    .types
                    .iter()
                    .map(|ty| ty.name)
                    .collect::<Vec<_>>()
                    .join(", ");
                review
                    .changes
                    .push(format!("Install {} with {names}", package.name));
            }
            for old in previous.into_iter().flat_map(|p| &p.types) {
                if package.definition(old.name).is_none() {
                    let name = old.name;
                    review.destructive = true;
                    review.changes.push(format!("Remove {name}"));
                    review.migrations.push(Migration::Remove(name));
                    match model.instances(name).count() {
                        0 => (),
                        1 => review.block(None, format!("1 entity still uses {name}.")),
                        n => review.block(None, format!("{n} entities still use {name}.")),
                    }
                    // Inspect the proposed definitions, excluding references removed in this update.
                    for ty in &final_types {
                        for (target, location) in ty.uses() {
                            if target == name {
                                review.block(
                                    catalog.path(ty.name),
                                    format!("{location} uses {name}"),
                                );
                            }
                        }
                    }
                }
            }
            for ty in &package.types {
                let name = ty.name;
                match previous.and_then(|p| p.definition(name)) {
                    Some(old) if old != ty => {
                        review.changed_types.push(name);
                        review.compare(model, update, old, ty);
                    }
                    Some(_) => (),
                    None => {
                        if !added.insert(name)
                            || catalog.kind(name) != "Unknown"
                            || catalog.types().any(|k| k == name)
                        {
                            review.block(catalog.path(name), format!("{name} already exists."));
                        }
                        if previous.is_some() {
                            review.changes.push(format!("Add {name} type"));
                        }
                        review.migrations.push(Migration::Create(name));
                    }
                }
            }
        }
        review
    }

    fn block(&mut self, path: Option<Name>, reason: String) {
        self.blockers.push(Blocker { path, reason });
    }

    pub fn affected_count(&self) -> usize {
        self.affected.len()
    }

    pub fn removes_references(&self) -> bool {
        !self.cleanup.is_empty()
    }

    fn compare(&mut self, model: &Inspector, update: &Update, old: &Definition, new: &Definition) {
        let catalog = model.catalog();
        let ty = old.name;
        let destination = |field: &Field| {
            update
                .renames
                .iter()
                .find(|r| r.ty == ty && r.group == field.group && r.from == field.name)
                .map_or(field.name, |r| r.to)
        };
        for field in &new.fields {
            let name = field.name;
            let previous = old
                .fields
                .iter()
                .find(|f| f.group == field.group && destination(f) == name);
            if previous == Some(field) {
                continue;
            }
            let Some(before) = previous else {
                let required = if field.optional {
                    "optional"
                } else {
                    "required"
                };
                self.changes
                    .push(format!("Add {ty}.{name} ({required}, initially unset)"));
                for path in model.instances(ty) {
                    self.affected.insert(path);
                    self.invalid = true;
                }
                continue;
            };
            if before.name != name {
                self.changes
                    .push(format!("Rename {ty}.{} to {name}", before.name));
                self.migrate(model, ty, *before, Some(name));
            }
            if before.kind != field.kind || before.optional != field.optional {
                let removed = match (before.kind.leaf(), field.kind.leaf()) {
                    (Kind::Choice(previous), Kind::Choice(next)) => previous
                        .iter()
                        .filter(|option| !next.contains(option))
                        .map(|option| format!("“{option}”"))
                        .collect::<Vec<_>>(),
                    _ => vec![],
                };
                let change = if removed.is_empty() {
                    let requirement = if field.optional {
                        "optional"
                    } else {
                        "required"
                    };
                    format!(
                        "Change {ty}.{name} to {} ({requirement})",
                        field.kind.label()
                    )
                } else {
                    format!(
                        "Remove {} from {ty}.{name}. Keep saved values.",
                        removed.join(", ")
                    )
                };
                self.changes.push(change);
                for path in model.instances(ty) {
                    let value = model.value(catalog.key(path), before.group, before.name);
                    if field.problem(value, catalog).is_some()
                        && before.problem(value, catalog).is_none()
                    {
                        self.invalid = true;
                        self.destructive = true;
                        self.affected.insert(path);
                    }
                }
            }
        }
        for f in &old.fields {
            if !new
                .fields
                .iter()
                .any(|n| n.group == f.group && n.name == destination(f))
            {
                self.changes
                    .push(format!("Remove {ty}.{} and its saved values", f.name));
                self.destructive = true;
                self.migrate(model, ty, *f, None);
            }
        }
        let child_name = |name| {
            update
                .child_rename
                .filter(|&(kind, from, _)| kind == ty && name == from)
                .map_or(name, |(_, _, to)| to)
        };
        for f in &old.children {
            let next = new.children.iter().find(|n| n.name == child_name(f.name));
            if next == Some(f) {
                continue;
            }
            let action = match next {
                Some(child) if child.name != f.name => {
                    format!("Rename {ty}.{} to {}", f.name, child.name)
                }
                Some(_) => format!("Change {ty}.{}", f.name),
                None => format!("Remove {ty}.{}", f.name),
            };
            self.changes.push(action);
            let mut blocked = 0;
            for parent in model.instances(ty) {
                let fits = !next.is_some_and(|child| child.named)
                    || catalog.members(parent, f.name).nth(1).is_none();
                for path in catalog.members(parent, f.name) {
                    if let Some(child) = next
                        && child
                            .kind
                            .is_none_or(|k| k == catalog.kind(catalog.key(path)))
                        && fits
                    {
                        if child.name != f.name {
                            self.migrations.push(Migration::Child {
                                path,
                                to: child.name,
                            });
                            self.affected.insert(path);
                        }
                    } else {
                        blocked += 1;
                    }
                }
            }
            if blocked > 0 {
                let noun = if blocked == 1 { "child" } else { "children" };
                self.block(
                    None,
                    format!("Move {blocked} {noun} out of {ty}.{} first.", f.name),
                );
            }
        }
        for f in &new.children {
            if !old.children.iter().any(|c| child_name(c.name) == f.name) {
                self.changes.push(format!("Add {ty}.{}", f.name));
            }
        }
    }

    fn migrate(&mut self, model: &Inspector, ty: Name, old: Field, to: Option<Name>) {
        let catalog = model.catalog();
        for path in model.instances(ty) {
            self.affected.insert(path);
            self.migrations.push(Migration::Field {
                key: catalog.key(path),
                old,
                to,
            });
        }
        if old.group != Group::Content {
            return;
        }
        for (owner, target) in catalog.field_references(ty, old.name) {
            let source = catalog.document(owner);
            if source.external_source.is_some()
                || model
                    .reference(source, catalog.document(target), true)
                    .is_none()
            {
                continue;
            }
            self.references += 1;
            if to.is_none() {
                self.cleanup.push((owner, target));
            }
        }
    }

    pub(super) fn apply(self, model: &mut Inspector, keep_references: bool) {
        if !keep_references {
            for (owner, target) in self.cleanup {
                model.remove(owner, target);
                let changes = model.changes.get_mut(owner).unwrap();
                if let Some(&v) = changes.editor.dependencies.get(target) {
                    changes.saved.dependencies.insert(target, v);
                } else {
                    changes.saved.dependencies.remove(target);
                }
            }
        }
        for migration in self.migrations {
            match migration {
                Migration::Create(name) => {
                    let root = model.catalog.library.root;
                    model
                        .catalog
                        .insert(name, root, "Items", "Entity type", name);
                    for target in [model.catalog.key(root), "Entity type"] {
                        model.add(name, model.catalog.document(target));
                    }
                    model.save(name);
                }
                Migration::Remove(name) => {
                    if let Some(path) = model.catalog.path(name) {
                        model.delete_child(path, false);
                    }
                }
                Migration::Child { path, to } => model.catalog.rename_collection(path, to),
                Migration::Field { key, old, to } => {
                    model
                        .catalog
                        .migrate_field(key, old.group, old.name, to, keep_references);
                    if let Some(changes) = model.changes.get_mut(key) {
                        let migrate = |edits: &mut Edits| {
                            if let Some(value) = edits.fields.remove(&(old.group, old.name))
                                && let Some(to) = to
                            {
                                edits.fields.insert((old.group, to), value);
                            }
                        };
                        migrate(&mut changes.editor);
                        migrate(&mut changes.saved);
                        migrate(&mut changes.baseline);
                        if old.group == Group::Content
                            && let Some(version) = changes.field_revisions.remove(old.name)
                            && let Some(to) = to
                        {
                            changes.field_revisions.insert(to, version);
                        }
                    }
                }
            }
        }
    }
}
