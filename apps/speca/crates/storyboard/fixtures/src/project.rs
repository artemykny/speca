mod documents;
mod fields;

use crate::files::ENTRIES;
use app::entities::Catalog;
use documents::DOCUMENTS;

pub fn catalog() -> Catalog {
    let values = DOCUMENTS
        .iter()
        .filter(|doc| doc.kind != "Entity type")
        .map(|doc| (doc.name, fields::initial(doc.name)));
    Catalog::new(ENTRIES, DOCUMENTS, fields::SCHEMAS, values)
}
