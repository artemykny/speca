use std::collections::HashMap;

use super::super::left_sidebar::PRODUCT_ENTITIES;

type Name = &'static str;

#[derive(Clone, Copy)]
pub(super) struct Document {
    pub name: Name,
    pub kind: Name,
    pub version: &'static str,
    dependencies: &'static [Name],
}

const fn doc(
    name: Name,
    kind: Name,
    version: &'static str,
    dependencies: &'static [Name],
) -> Document {
    Document {
        name,
        kind,
        version,
        dependencies,
    }
}

// These examples have unique names, including the parent folders and type definitions.
const DOCUMENTS: &[Document] = &[
    doc("Product", "Folder", "172e", &[]),
    doc("Design", "Folder", "23a1", &[]),
    doc("Emails", "Folder", "3e51", &[]),
    doc("Entity type", "Entity type", "48fa", &[]),
    doc("Feature", "Entity type", "f921", &["Entity type"]),
    doc("Screen", "Entity type", "e750", &["Entity type"]),
    doc("Brief", "Entity type", "78e0", &["Entity type"]),
    doc("brief.md", "Brief", "0e49", &["Brief"]),
    doc("Cart", "Feature", "3c12", &["Product", "Feature"]),
    doc(
        "Checkout",
        "Feature",
        "d982",
        &["Product", "Feature", "Cart"],
    ),
    doc(
        "Orders",
        "Feature",
        "07bf",
        &["Product", "Feature", "Checkout"],
    ),
    doc(
        "Cart drawer",
        "Screen",
        "ef22",
        &["Design", "Screen", "Cart"],
    ),
    doc(
        "Payment form",
        "Screen",
        "8b16",
        &["Design", "Screen", "Checkout"],
    ),
    doc(
        "Receipt",
        "Screen",
        "a35f",
        &["Design", "Screen", "Payment form"],
    ),
    doc(
        "Order emails",
        "Feature",
        "911e",
        &["Emails", "Feature", "Receipt"],
    ),
    doc(
        "Refunds",
        "Feature",
        "64ad",
        &["Emails", "Feature", "Orders"],
    ),
];

fn document(name: Name) -> Document {
    *DOCUMENTS
        .iter()
        .find(|doc| doc.name == name)
        .expect("known workspace document")
}

impl Document {
    fn candidates(self) -> impl Iterator<Item = Name> {
        // Keep the add menu short and avoid offering references that can create a cycle.
        let choices: &[Name] = match self.name {
            "Cart" => &["brief.md"],
            "Checkout" => &["brief.md", "Cart"],
            "Orders" => &["Cart", "Checkout"],
            "Order emails" | "Refunds" => &["Orders", "Receipt"],
            _ if self.kind == "Screen" => PRODUCT_ENTITIES,
            _ => &[],
        };
        self.dependencies
            .iter()
            .filter(move |name| !choices.contains(name))
            .chain(choices)
            .copied()
    }

    fn initial_version(self, target: Document, outdated: bool) -> Option<&'static str> {
        if outdated && self.name == "Payment form" && target.name == "Checkout" {
            return Some("c4e7");
        }
        self.dependencies
            .contains(&target.name)
            .then_some(target.version)
    }
}

#[derive(Default)]
pub(super) struct Inspector {
    pub autonomy: HashMap<Name, usize>,
    pub selected: HashMap<Name, Name>,
    edits: HashMap<(Name, Name), Option<&'static str>>,
}

pub(super) struct Details {
    pub document: Document,
    pub autonomy: usize,
    pub selected: Option<Name>,
    pub depends_on: Vec<(Document, &'static str)>,
    pub used_by: Vec<(Document, &'static str)>,
    pub available: Vec<Document>,
    pub outdated_reason: Option<String>,
}

impl Inspector {
    pub fn add(&mut self, source: Name, target: Document) {
        self.edits
            .insert((source, target.name), Some(target.version));
    }

    pub fn remove(&mut self, source: Name, target: Name) {
        self.edits.insert((source, target), None);
        for (from, to) in [(source, target), (target, source)] {
            if self.selected.get(from) == Some(&to) {
                self.selected.remove(from);
            }
        }
    }

    pub fn details(&self, name: Name, outdated: bool) -> Details {
        let active = document(name);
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
        for target in active.candidates().map(document) {
            let recorded = reference(active, target);
            changed |= recorded != active.initial_version(target, outdated);
            if let Some(version) = recorded {
                depends_on.push((target, version));
                if version != target.version {
                    outdated_reason = Some(format!(
                        "{} changed from @{version} to @{}.",
                        target.name, target.version
                    ));
                }
            } else {
                available.push(target);
            }
        }
        if changed && outdated_reason.is_none() {
            outdated_reason = Some("Dependencies have changed since the last refresh.".into());
        }
        // Derive reverse references from the same edits when switching tabs.
        let used_by = DOCUMENTS
            .iter()
            .filter_map(|&source| Some((source, reference(source, active)?)))
            .collect();
        Details {
            document: active,
            selected: self.selected.get(name).copied(),
            autonomy: self.autonomy.get(name).copied().unwrap_or_default(),
            depends_on,
            used_by,
            available,
            outdated_reason,
        }
    }
}

#[test]
fn edits_follow_their_document_and_update_reverse_references() {
    let mut inspector = Inspector::default();
    let payment_version = |state: &Inspector| {
        state
            .details("Checkout", true)
            .used_by
            .into_iter()
            .find(|(doc, _)| doc.name == "Payment form")
            .map(|(_, version)| version)
    };
    assert_eq!(payment_version(&inspector), Some("c4e7"));
    inspector.autonomy.insert("Payment form", 2);
    inspector.selected.insert("Checkout", "Payment form");
    inspector.remove("Payment form", "Checkout");
    assert_eq!(payment_version(&inspector), None);
    let checkout = inspector.details("Checkout", true);
    assert_eq!(checkout.selected, None);
    assert_eq!(checkout.autonomy, 0);
    assert!(checkout.used_by.iter().any(|(doc, _)| doc.name == "Orders"));
    inspector.add("Payment form", checkout.document);
    assert_eq!(payment_version(&inspector), Some("d982"));
    assert_eq!(inspector.details("Payment form", true).autonomy, 2);
}
