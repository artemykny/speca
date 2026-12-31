use super::*;

#[test]
fn reviews_reopen_next_to_their_file_and_keep_the_agent_in_context() {
    let mut nav = Navigation::new(&["a", "b"]);
    nav.visit(Tab::Review("a"));
    nav.visit(Tab::File("b"));
    nav.visit(Tab::Review("b"));
    nav.visit(Tab::Review("a"));
    assert_eq!(
        nav.tabs,
        [
            Tab::File("a"),
            Tab::Review("a"),
            Tab::File("b"),
            Tab::Review("b")
        ]
    );
    nav.visit(Tab::Agent);
    assert_eq!(nav.review_path(), Some("a"));
    nav.close(4);
    assert_eq!(nav.current(), Some(Tab::Review("a")));
    nav.close(1);
    assert_eq!(nav.review_path(), Some("b"));
}

#[test]
fn closing_agent_restores_the_previous_tab_and_preserves_forward_history() {
    let mut nav = Navigation::new(&["a.md", "b.md", "c.md"]);
    let files = nav.tabs.clone();
    nav.visit(Tab::File("b.md"));
    nav.visit(Tab::Agent);
    nav.visit(Tab::Agent);
    assert_eq!(nav.tabs.len(), files.len() + 1);
    assert_eq!(nav.history.len(), 3);
    assert_eq!(nav.path(), Some("b.md"));
    nav.visit(Tab::File("c.md"));
    nav.position -= 1;
    assert_eq!(nav.current(), Some(Tab::Agent));
    nav.close(files.len());
    assert_eq!(nav.tabs, files);
    assert_eq!(nav.current(), Some(Tab::File("b.md")));
    assert_eq!(nav.history, files);
    nav.position += 1;
    assert_eq!(nav.path(), Some("c.md"));
}

#[test]
fn agent_works_without_a_selected_file() {
    let mut nav = Navigation::default();
    nav.visit(Tab::Agent);
    assert_eq!(nav.path(), None);
    nav.close(0);
    assert_eq!(nav.current(), None);
    nav.add();
    nav.visit(Tab::Agent);
    nav.close(1);
    assert_eq!(nav.current(), Some(Tab::Untitled(1)));
    assert_eq!(nav.path(), None);
}
