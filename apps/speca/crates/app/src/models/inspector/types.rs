mod review;

use super::{Group, Inspector, Name};
use crate::models::fields::{ChildField, Field, Kind, Schema, SchemaRef};
pub(crate) use review::Review;

use std::{
    collections::HashSet,
    hash::Hash,
    sync::{LazyLock, Mutex},
};

// Catalog keys and field kinds in the prototype have static lifetimes.
// Intern submitted names, option sets and nested kinds once across branches and resets.
type Pool<T> = LazyLock<Mutex<HashSet<&'static T>>>;

fn intern<T: ?Sized + Eq + Hash>(pool: &Pool<T>, value: Box<T>) -> &'static T {
    let mut entries = pool.lock().unwrap();
    if let Some(&known) = entries.get(&*value) {
        return known;
    }
    let item: &'static T = Box::leak(value);
    entries.insert(item);
    item
}

pub(crate) fn symbol(text: &str) -> Name {
    static NAMES: Pool<str> = LazyLock::new(Default::default);
    intern(&NAMES, text.trim().into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Local,
    Plugin,
    Git {
        repository: Name,
        path: Name,
        revision: Name,
    },
}

impl Source {
    pub(crate) fn origin(self) -> Name {
        match self {
            Self::Local => "Local",
            Self::Plugin => "SDK",
            Self::Git { .. } => "Installed",
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Definition {
    pub name: Name,
    pub fields: Vec<Field>,
    pub children: Vec<ChildField>,
    pub operations: Vec<Operation>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Operation {
    pub name: Name,
    pub arguments: Vec<Field>,
    pub result: Kind,
}

impl From<Schema> for Definition {
    fn from(schema: Schema) -> Self {
        Self {
            name: schema.name,
            fields: schema.fields.to_vec(),
            children: schema.children.to_vec(),
            operations: vec![],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Container {
    Array,
    Map,
}

impl Container {
    pub(crate) fn containing(self, kind: Kind) -> Kind {
        static ITEMS: Pool<Kind> = LazyLock::new(Default::default);
        let item = intern(&ITEMS, Box::new(kind));
        match self {
            Self::Array => Kind::Array(item),
            Self::Map => Kind::Map(item),
        }
    }
}

impl Kind {
    pub(crate) fn selection(options: &[String]) -> Self {
        static OPTIONS: Pool<[Name]> = LazyLock::new(Default::default);
        Self::Choice(intern(
            &OPTIONS,
            options.iter().map(|s| symbol(s)).collect(),
        ))
    }

    pub(crate) fn leaf(self) -> Self {
        match self {
            Self::Array(inner) | Self::Map(inner) => inner.leaf(),
            value => value,
        }
    }

    fn target(self) -> Option<Name> {
        match self.leaf() {
            Self::Entity(name) => Some(name),
            _ => None,
        }
    }
}

impl Definition {
    pub(crate) fn schema(&self) -> SchemaRef<'_> {
        SchemaRef {
            name: self.name,
            fields: &self.fields,
            children: &self.children,
        }
    }

    // Include empty collections and nested field types even if no value uses them yet.
    fn uses(&self) -> Vec<(Name, String)> {
        let mut uses = vec![];
        let name = self.name;
        for f in &self.fields {
            if let Some(target) = f.kind.target() {
                uses.push((target, format!("{name}.{}", f.name)));
            }
        }
        for f in &self.children {
            if let Some(target) = f.kind {
                uses.push((target, format!("{name}.{}", f.name)));
            }
        }
        for op in &self.operations {
            for arg in &op.arguments {
                if let Some(target) = arg.kind.target() {
                    uses.push((target, format!("{name}.{} argument {}", op.name, arg.name)));
                }
            }
            if let Some(target) = op.result.target() {
                uses.push((target, format!("{name}.{} return type", op.name)));
            }
        }
        uses
    }
}

#[derive(Clone)]
pub struct Package {
    pub name: Name,
    pub source: Source,
    pub types: Vec<Definition>,
}

impl Package {
    pub(crate) fn definition(&self, name: &str) -> Option<&Definition> {
        self.types.iter().find(|ty| ty.name == name)
    }

    pub(crate) fn origin(&self) -> Name {
        self.source.origin()
    }
}

#[derive(Clone)]
pub struct Rename {
    pub ty: Name,
    pub group: Group,
    pub from: Name,
    pub to: Name,
}

#[derive(Clone)]
pub struct Release {
    pub package: Package,
    pub renames: Vec<Rename>,
}

#[derive(Clone, Default)]
pub struct Library {
    pub root: Name,
    pub packages: Vec<Package>,
    pub marketplace: Vec<Release>,
}

impl Library {
    pub(crate) fn package(&self, name: &str) -> Option<&Package> {
        self.packages.iter().find(|p| p.name == name)
    }

    pub(crate) fn owner(&self, ty: &str) -> Option<&Package> {
        self.packages.iter().find(|p| p.definition(ty).is_some())
    }

    pub(crate) fn remote(&self, name: &str) -> Option<&Release> {
        self.marketplace.iter().find(|r| r.package.name == name)
    }

    pub(crate) fn dependencies(&self, package: &Package) -> Vec<Name> {
        let mut names = vec![];
        for (ty, _) in package.types.iter().flat_map(Definition::uses) {
            if let Some(owner) = self.owner(ty)
                && owner.name != package.name
                && !names.contains(&owner.name)
            {
                names.push(owner.name);
            }
        }
        names
    }

    pub(crate) fn install(&self, release: &Release) -> Update {
        let mut update = Update::default();
        let Source::Git { repository, .. } = release.package.source else {
            unreachable!("A marketplace release has a Git source")
        };
        let mut queued = HashSet::new();
        let mut pending = vec![release];
        while let Some(next) = pending.pop() {
            let package = &next.package;
            if !queued.insert(package.name) {
                continue;
            }
            if let Some(existing) = self.package(package.name) {
                match (existing.source, package.source) {
                    (
                        Source::Git {
                            repository: a,
                            path: x,
                            ..
                        },
                        Source::Git {
                            repository: b,
                            path: y,
                            ..
                        },
                    ) if a == b && x == y => {}
                    _ => update.errors.push(format!(
                        "{} already exists from a different source.",
                        package.name
                    )),
                }
            }
            for (ty, _) in package.types.iter().flat_map(Definition::uses) {
                // Let the removal check report uses left in a replacement definition.
                if package.definition(ty).is_some()
                    || self
                        .package(package.name)
                        .is_some_and(|p| p.definition(ty).is_some())
                {
                    continue;
                }
                let Some(dep) = self
                    .marketplace
                    .iter()
                    .find(|r| r.package.definition(ty).is_some())
                else {
                    update.errors.push(format!(
                        "{} requires {ty}, which is missing from this repository.",
                        package.name
                    ));
                    continue;
                };
                if !matches!(dep.package.source, Source::Git {repository: repo, ..} if repository == repo)
                {
                    update.errors.push(format!(
                        "{} requires {} from another repository.",
                        package.name, dep.package.name
                    ));
                } else {
                    pending.push(dep);
                }
            }
            if self
                .package(package.name)
                .is_none_or(|p| p.source != package.source)
            {
                update.packages.push(package.clone());
                update.renames.extend(next.renames.clone());
            }
        }
        update
    }
}

/// A proposed replacement for one local package or an entire Git dependency closure.
#[derive(Clone, Default)]
pub(crate) struct Update {
    pub packages: Vec<Package>,
    pub renames: Vec<Rename>,
    pub child_rename: Option<(Name, Name, Name)>,
    errors: Vec<String>,
}

impl Update {
    pub fn local(package: Package) -> Self {
        Self {
            packages: vec![package],
            ..Self::default()
        }
    }
}

impl Inspector {
    pub(crate) fn instances(&self, ty: Name) -> impl Iterator<Item = Name> + '_ {
        self.catalog
            .entries
            .iter()
            .copied()
            .filter(move |&path| self.catalog.kind(self.catalog.key(path)) == ty)
    }

    pub(crate) fn review(&self, update: &Update) -> Review {
        Review::new(self, update)
    }

    pub(crate) fn apply_types(&mut self, update: Update, keep_references: bool) -> bool {
        let review = self.review(&update);
        if !review.blockers.is_empty() {
            return false;
        }
        review.apply(self, keep_references);
        let library = std::sync::Arc::make_mut(&mut self.catalog.library);
        for package in update.packages {
            if let Some(old) = library.packages.iter_mut().find(|p| p.name == package.name) {
                *old = package;
            } else {
                library.packages.push(package);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests;
