use super::*;

#[test]
fn unknown_entities_have_no_fields() {
    assert!(values("Missing", &Inspector::default()).is_empty());
}
