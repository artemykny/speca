use std::collections::HashMap;

use serde_json::Value;

use super::super::left_sidebar::PRODUCT_ENTITIES;

type Name = &'static str;

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum Group {
    Brief,
    Content,
}

#[derive(Clone, Copy)]
pub(super) struct Document {
    pub name: Name,
    pub kind: Name,
    pub version: u32,
    child_field: Name,
    dependencies: &'static [Name],
}

const fn doc(name: Name, kind: Name, version: u32, dependencies: &'static [Name]) -> Document {
    Document {
        name,
        kind,
        version,
        child_field: "Items",
        dependencies,
    }
}

// These examples have unique names, including the parent folders and type definitions.
const DOCUMENTS: &[Document] = &[
    doc("Product", "Folder", 0x172e, &[]),
    doc("Design", "Folder", 0x23a1, &[]),
    doc("Emails", "Folder", 0x3e51, &["Product"]),
    doc("Entity types", "Folder", 0xac8b, &[]),
    doc("Entity type", "Entity type", 0x48fa, &[]),
    doc(
        "Feature",
        "Entity type",
        0xf921,
        &["Entity types", "Entity type"],
    ),
    doc(
        "Screen",
        "Entity type",
        0xe750,
        &["Entity types", "Entity type"],
    ),
    doc(
        "Component",
        "Entity type",
        0x1af4,
        &["Entity types", "Entity type"],
    ),
    doc(
        "Design rule",
        "Entity type",
        0x7d35,
        &["Entity types", "Entity type"],
    ),
    doc("Brief", "Entity type", 0x78e0, &["Entity type"]),
    doc("brief.md", "Brief", 0x0e49, &["Brief"]),
    doc("Cart", "Feature", 0x3c12, &["Product", "Feature"]),
    doc(
        "Checkout",
        "Feature",
        0xd982,
        &["Product", "Feature", "Cart"],
    ),
    doc(
        "Specification",
        "Entity type",
        0x5c28,
        &["Entity types", "Entity type"],
    ),
    doc(
        "Guest checkout",
        "Specification",
        0x65ef,
        &["Checkout", "Specification"],
    )
    .in_field("Steps"),
    doc(
        "Delivery options",
        "Specification",
        0x429a,
        &["Checkout", "Specification"],
    )
    .in_field("Steps"),
    doc(
        "Payment rules",
        "Specification",
        0xd780,
        &["Checkout", "Specification"],
    )
    .in_field("Rules"),
    doc(
        "Delivery area",
        "Specification",
        0x19b0,
        &["Checkout", "Specification"],
    )
    .in_field("Rules"),
    doc(
        "Orders",
        "Feature",
        0x07bf,
        &["Product", "Feature", "Checkout"],
    ),
    doc(
        "Cart drawer",
        "Screen",
        0xef22,
        &["Design", "Screen", "Cart"],
    ),
    doc(
        "Payment form",
        "Screen",
        0x8b16,
        &["Design", "Screen", "Checkout"],
    ),
    doc(
        "Card selector",
        "Component",
        0x758f,
        &["Payment form", "Component"],
    )
    .in_field("Components"),
    doc(
        "Billing address",
        "Component",
        0x3441,
        &["Payment form", "Component"],
    )
    .in_field("Components"),
    doc(
        "Order total",
        "Component",
        0x5fd2,
        &["Payment form", "Component"],
    )
    .in_field("Components"),
    doc(
        "Inline errors",
        "Design rule",
        0x9ca5,
        &["Payment form", "Design rule"],
    )
    .in_field("Design rules"),
    doc(
        "Payment progress",
        "Design rule",
        0x734c,
        &["Payment form", "Design rule"],
    )
    .in_field("Design rules"),
    doc(
        "Receipt",
        "Screen",
        0xa35f,
        &["Design", "Screen", "Payment form"],
    ),
    doc(
        "Order emails",
        "Feature",
        0x911e,
        &["Emails", "Feature", "Receipt"],
    ),
    doc(
        "Refunds",
        "Feature",
        0x64ad,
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
    const fn in_field(mut self, field: Name) -> Self {
        self.child_field = field;
        self
    }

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

    fn initial_version(self, target: Document, outdated: bool) -> Option<u32> {
        if outdated && self.name == "Payment form" && target.name == "Checkout" {
            return Some(0xc4e7);
        }
        self.dependencies
            .contains(&target.name)
            .then_some(target.version)
    }
}

#[derive(Default)]
struct Changes {
    fields: HashMap<(Group, Name), Value>,
    revision: u32,
}

#[derive(Default)]
pub struct Inspector {
    pub(super) autonomy: HashMap<Name, usize>,
    pub(super) selected: HashMap<Name, Name>,
    edits: HashMap<(Name, Name), Option<u32>>,
    changes: HashMap<Name, Changes>,
}

pub(super) struct Details {
    pub document: Document,
    pub autonomy: usize,
    pub selected: Option<Name>,
    pub depends_on: Vec<(Document, u32)>,
    pub used_by: Vec<(Document, u32)>,
    pub available: Vec<Document>,
    pub outdated_reason: Option<String>,
}

impl Inspector {
    pub fn changed(&self, name: Name, group: Group, field: Name) -> Option<&Value> {
        self.changes.get(name)?.fields.get(&(group, field))
    }

    pub fn change(&mut self, name: Name, group: Group, field: Name, value: Value) {
        let changes = self.changes.entry(name).or_default();
        let key = (group, field);
        if changes.fields.get(&key) == Some(&value) {
            return;
        }
        if group == Group::Content {
            // Keep one working revision until a dependency records it.
            let version = document(name).version + changes.revision;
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

    pub fn kind(name: Name) -> Name {
        document(name).kind
    }

    pub fn child_field(name: Name) -> Name {
        document(name).child_field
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

    pub(super) fn add(&mut self, source: Name, target: Document) {
        self.edits
            .insert((source, target.name), Some(target.version));
    }

    pub(super) fn remove(&mut self, source: Name, target: Name) {
        self.edits.insert((source, target), None);
        for (from, to) in [(source, target), (target, source)] {
            if self.selected.get(from) == Some(&to) {
                self.selected.remove(from);
            }
        }
    }

    pub(in crate::stories) fn dependency_summary(&self, name: Name) -> String {
        let details = self.details(name, true);
        let names: Vec<_> = details.depends_on.iter().map(|(doc, _)| doc.name).collect();
        let mut summary = match names.as_slice() {
            [] => format!("{name} has no dependencies."),
            [only] => format!("{name} depends on {only}."),
            [first, second] => format!("{name} depends on {first} and {second}."),
            [rest @ .., last] => format!("{name} depends on {}, and {last}.", rest.join(", ")),
        };
        if let Some(reason) = details.outdated_reason {
            summary.push_str("\n\n");
            summary.push_str(&reason);
        }
        summary
    }

    pub(super) fn details(&self, name: Name, outdated: bool) -> Details {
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
        let used_by = DOCUMENTS
            .iter()
            .filter_map(|&source| {
                reference(source, active).map(|version| (self.current(source), version))
            })
            .collect();
        Details {
            document: self.current(active),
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
fn dependency_summary_tracks_removed_dependencies_and_their_versions() {
    let mut inspector = Inspector::default();
    let name = "Payment form";
    assert_eq!(
        inspector.dependency_summary(name),
        "Payment form depends on Design, Screen, and Checkout.\n\nCheckout changed from @c4e7 to @d982."
    );
    inspector.remove(name, "Checkout");
    assert_eq!(
        inspector.dependency_summary(name),
        "Payment form depends on Design and Screen.\n\nDependencies have changed since the last refresh."
    );
    inspector.remove(name, "Design");
    inspector.remove(name, "Screen");
    assert!(
        inspector
            .dependency_summary(name)
            .starts_with("Payment form has no dependencies.")
    );
}

#[test]
fn brief_edits_affect_freshness_while_content_changes_the_revision() {
    let mut inspector = Inspector::default();
    assert_eq!(Inspector::kind("Cart"), "Feature");
    assert_eq!(inspector.changed("Cart", Group::Content, "Summary"), None);
    inspector.change("Cart", Group::Content, "Summary", "U".into());
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c13);
    inspector.change("Cart", Group::Content, "Summary", "Updated".into());
    assert_eq!(
        inspector.changed("Cart", Group::Content, "Summary"),
        Some(&Value::from("Updated"))
    );
    assert_eq!(inspector.details("Cart", true).outdated_reason, None);
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c13);
    assert_eq!(
        inspector
            .details("Checkout", true)
            .outdated_reason
            .as_deref(),
        Some("Cart changed from @3c12 to @3c13.")
    );
    assert_eq!(inspector.details("Orders", true).outdated_reason, None);
    inspector.remove("Checkout", "Cart");
    let cart = inspector.details("Cart", true).document;
    inspector.add("Checkout", cart);
    inspector.change("Cart", Group::Content, "Summary", "Updated again".into());
    assert_eq!(
        inspector
            .details("Checkout", true)
            .outdated_reason
            .as_deref(),
        Some("Cart changed from @3c13 to @3c14.")
    );

    inspector.revert("Cart", Group::Content, "Summary");
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c12);

    inspector.change(
        "Orders",
        Group::Brief,
        "Intent",
        "Include guest orders.".into(),
    );
    assert!(inspector.details("Orders", true).outdated_reason.is_some());
    assert_eq!(inspector.details("Orders", true).document.version, 0x07bf);
    assert_eq!(inspector.details("Refunds", true).outdated_reason, None);
}

#[test]
fn matching_field_names_in_each_group_keep_separate_values_and_revisions() {
    let mut inspector = Inspector::default();
    inspector.change("Cart", Group::Brief, "Options", Value::Null);
    assert!(inspector.details("Cart", true).outdated_reason.is_some());
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c12);
    assert_eq!(inspector.changed("Cart", Group::Content, "Options"), None);

    let options = serde_json::json!({"gift": true, "quantities": [1, 2]});
    inspector.change("Cart", Group::Content, "Options", options.clone());
    inspector.change("Cart", Group::Content, "Options", options.clone());
    assert_eq!(
        inspector.changed("Cart", Group::Brief, "Options"),
        Some(&Value::Null)
    );
    assert_eq!(
        inspector.changed("Cart", Group::Content, "Options"),
        Some(&options)
    );
    assert_eq!(inspector.details("Cart", true).document.version, 0x3c13);
    assert_eq!(inspector.changed("Orders", Group::Content, "Options"), None);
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
    assert_eq!(payment_version(&inspector), Some(0xc4e7));
    inspector.autonomy.insert("Payment form", 2);
    inspector.selected.insert("Checkout", "Payment form");
    inspector.remove("Payment form", "Checkout");
    assert_eq!(payment_version(&inspector), None);
    let checkout = inspector.details("Checkout", true);
    assert_eq!(checkout.selected, None);
    assert_eq!(checkout.autonomy, 0);
    assert!(checkout.used_by.iter().any(|(doc, _)| doc.name == "Orders"));
    inspector.add("Payment form", checkout.document);
    assert_eq!(payment_version(&inspector), Some(0xd982));
    assert_eq!(inspector.details("Payment form", true).autonomy, 2);
}
