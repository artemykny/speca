use super::*;

#[test]
fn unknown_entity_has_no_references() {
    let details = Inspector::default().details("Missing", true);
    assert_eq!(details.document.name, "Missing");
    assert_eq!(details.document.kind, "Unknown");
    assert!(details.depends_on.is_empty());
    assert!(details.used_by.is_empty());
    assert!(details.available.is_empty());
}
