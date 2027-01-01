use super::Explorer;

#[test]
fn collapsed_parent_represents_its_selected_child() {
    let mut explorer = Explorer::default();
    explorer.collapsed.insert("Parent");
    let catalog = super::Catalog::new(&["Parent", "Parent/Child", "Sibling"], &[], &[], []);
    let rows = explorer.rows(&catalog, Some("Parent/Child"));
    assert_eq!(
        rows.map(|row| (row.path, row.active)).collect::<Vec<_>>(),
        [("Parent", true), ("Sibling", false)],
    );
}
