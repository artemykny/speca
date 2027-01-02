mod documents;
mod fields;
mod files;
mod packages;
pub(crate) use packages::library;
pub(crate) mod go;

use app::{entities::Catalog, models::inspector::Document};
use documents::DOCUMENTS;
use files::ENTRIES;
use std::sync::LazyLock;

struct Project {
    paths: Vec<&'static str>,
    documents: Vec<Document>,
}

impl Project {
    fn new(with_retry: bool) -> Self {
        let mut paths = ENTRIES.to_vec();
        let (definitions, code): (Vec<_>, Vec<_>) = go::entries(with_retry)
            .filter(|(_, doc, _)| doc.external_source.is_none())
            .map(|(path, ..)| path)
            .partition(|p| p.starts_with("Entity types/"));
        let types = paths.iter().position(|&p| p == "Entity types/").unwrap();
        paths.splice(types + 1..types + 1, definitions);
        paths.splice(types..types, code);
        let documents = DOCUMENTS
            .iter()
            .copied()
            .chain(go::entries(with_retry).map(|(_, doc, _)| doc))
            .collect();
        Self { paths, documents }
    }

    fn catalog(&'static self) -> Catalog {
        let values = DOCUMENTS
            .iter()
            .filter(|doc| doc.kind != "Entity type")
            .map(|doc| (doc.name, fields::initial(doc.name)))
            .chain(
                go::entries(self.paths.contains(&go::RETRY))
                    .map(|(_, doc, values)| (doc.name, values.clone())),
            );
        Catalog::new(&self.paths, &self.documents, fields::SCHEMAS, values)
            .with_custom_types(go::TYPES)
            .with_library(library(false))
    }
}

pub fn catalog() -> Catalog {
    static ORIGINAL: LazyLock<Project> = LazyLock::new(|| Project::new(false));
    static CATALOG: LazyLock<Catalog> = LazyLock::new(|| ORIGINAL.catalog());
    CATALOG.clone()
}

#[cfg(debug_assertions)]
pub(crate) fn fresh_catalog() -> Catalog {
    // Start with current inputs so only the change under test triggers propagation.
    static PROJECT: LazyLock<Project> = LazyLock::new(|| {
        let mut project = Project::new(false);
        for doc in &mut project.documents {
            doc.recorded_versions = &[];
        }
        project
    });
    static CATALOG: LazyLock<Catalog> = LazyLock::new(|| PROJECT.catalog());
    CATALOG.clone()
}

#[cfg(debug_assertions)]
pub(crate) fn checkout_catalog() -> Catalog {
    static UPDATED: LazyLock<Project> = LazyLock::new(|| Project::new(true));
    static CATALOG: LazyLock<Catalog> = LazyLock::new(|| UPDATED.catalog());
    CATALOG.clone()
}
