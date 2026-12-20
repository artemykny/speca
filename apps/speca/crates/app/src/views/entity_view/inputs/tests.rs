use super::*;

#[test]
fn nested_values_keep_their_types_and_reject_invalid_entries() {
    use serde_json::json;
    let catalog = Catalog::default();
    let kind = Kind::Map(&Kind::Array(&Kind::Number));
    let source = json!({"steps": [-1, 0.25, 4], "empty": []});
    let mut draft = InputValue::new(kind, Some(&source));
    assert_eq!(draft.parse(kind, &catalog).unwrap(), source);
    if let InputValue::Rows(rows) = &mut draft {
        rows[0].0 = rows[1].0.clone();
    }
    assert!(draft.parse(kind, &catalog).is_err());
    for (kind, raw) in [
        (Kind::Map(&Kind::Boolean), json!({"": true})),
        (Kind::Number, json!("3.2.1")),
        (Kind::Number, json!("NaN")),
        (Kind::Choice(&["Draft", "Approved"]), json!("Retired")),
        (Kind::Choice(&["Draft"]), Value::Null),
    ] {
        assert!(
            InputValue::new(kind, Some(&raw))
                .parse(kind, &catalog)
                .is_err()
        );
    }
}
