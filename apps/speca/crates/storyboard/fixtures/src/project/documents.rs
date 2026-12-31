use crate::files::PRODUCT_ENTITIES;
use app::models::inspector::Document;

type Name = &'static str;

const fn doc(name: Name, kind: Name, version: u32, dependencies: &'static [Name]) -> Document {
    Document {
        name,
        file: None,
        kind,
        version,
        external_source: None,
        child_field: "Items",
        dependencies,
        choices: &[],
        recorded_versions: &[],
    }
}

// These examples have unique names, including the parent folders and type definitions.
pub(super) const DOCUMENTS: &[Document] = &[
    doc("Product", "Folder", 0x172e, &[]),
    doc("Design", "Folder", 0x23a1, &[]),
    doc("Emails", "Folder", 0x3e51, &["Product"]),
    doc("Entity types", "Folder", 0xac8b, &[]),
    doc("Entity type", "Entity type", 0x48fa, &[]),
    doc(
        "Entity type package",
        "Entity type",
        0x75b3,
        &["Entity type"],
    ),
    doc("Folder", "Entity type", 0x6a11, &["Entity type"]),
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
    doc("Cart", "Feature", 0x3c12, &["Product", "Feature"]).choices(&["brief.md"]),
    doc(
        "Checkout",
        "Feature",
        0xd982,
        &["Product", "Feature", "Cart"],
    )
    .choices(&["brief.md", "Cart"]),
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
    )
    .choices(&["Cart", "Checkout"]),
    doc(
        "Cart drawer",
        "Screen",
        0xef22,
        &["Design", "Screen", "Cart"],
    )
    .choices(PRODUCT_ENTITIES),
    doc(
        "Payment form",
        "Screen",
        0x8b16,
        &["Design", "Screen", "Checkout"],
    )
    .choices(PRODUCT_ENTITIES)
    .recorded_versions(&[("Checkout", 0xc4e7)]),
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
    )
    .choices(PRODUCT_ENTITIES),
    doc(
        "Order emails",
        "Feature",
        0x911e,
        &["Emails", "Feature", "Receipt"],
    )
    .choices(&["Orders", "Receipt"]),
    doc(
        "Refunds",
        "Feature",
        0x64ad,
        &["Emails", "Feature", "Orders"],
    )
    .choices(&["Orders", "Receipt"]),
];
