mod documents;
mod fields;
pub(crate) mod go;

use crate::files::ENTRIES;
use app::{entities::Catalog, models::inspector::Document};
use documents::DOCUMENTS;
use std::sync::LazyLock;

pub fn catalog() -> Catalog {
    static PATHS: LazyLock<Vec<&str>> = LazyLock::new(|| {
        let mut paths = ENTRIES.to_vec();
        let (definitions, code): (Vec<_>, Vec<_>) = go::entries()
            .filter(|(_, doc, _)| doc.external_source.is_none())
            .map(|(path, ..)| path)
            .partition(|p| p.starts_with("Entity types/"));
        let types = paths.iter().position(|&p| p == "Entity types/").unwrap();
        paths.splice(types + 1..types + 1, definitions);
        paths.splice(types..types, code);
        paths
    });
    static DOCS: LazyLock<Vec<Document>> = LazyLock::new(|| {
        DOCUMENTS
            .iter()
            .copied()
            .chain(go::entries().map(|(_, doc, _)| doc))
            .collect()
    });
    static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
        let values = DOCUMENTS
            .iter()
            .filter(|doc| doc.kind != "Entity type")
            .map(|doc| (doc.name, fields::initial(doc.name)))
            .chain(go::entries().map(|(_, doc, values)| (doc.name, values.clone())));
        Catalog::new(&PATHS, &DOCS, fields::SCHEMAS, values).with_custom_types(go::TYPES)
    });
    CATALOG.clone()
}
