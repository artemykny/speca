use super::STORY;
use gpui::px;

#[gpui::test]
fn variants_wrap_within_a_narrow_preview(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    gallery.update(cx, |g, cx| {
        g.story.case = 1;
        cx.notify();
    });
    cx.simulate_resize(gpui::size(px(390.), px(340.)));
    cx.run_until_parked();
    let viewport = cx.debug_bounds("preview-viewport").unwrap();
    let first = cx.debug_bounds("example-button-0").unwrap();
    let last = cx.debug_bounds("example-button-5").unwrap();
    assert!(first.left() >= viewport.left() && last.right() <= viewport.right());
    assert!(last.top() >= first.bottom());
}

#[gpui::test]
fn generated_props_edit_the_preview_and_reset_to_the_typed_defaults(cx: &mut gpui::TestAppContext) {
    use crate::tests::click;
    use gpui::{Modifiers, point, size};
    let (gallery, cx) = cx.add_window_view(crate::Gallery::new);
    gallery.update(cx, |g, cx| g.set_story(&STORY, 0, cx));
    cx.simulate_resize(size(px(1160.), px(900.)));
    cx.run_until_parked();
    let button = cx.debug_bounds("example-button-0").unwrap();
    let sizes = cx.debug_bounds("control-Size").unwrap();
    cx.simulate_click(
        point(sizes.right() - px(16.), sizes.center().y),
        Modifiers::none(),
    );
    let large = cx.debug_bounds("example-button-0").unwrap();
    assert!(large.size.height > button.size.height);
    let icons = cx.debug_bounds("control-Icon").unwrap();
    cx.simulate_click(
        point(icons.right() - px(16.), icons.center().y),
        Modifiers::none(),
    );
    let icon = cx.debug_bounds("example-button-0").unwrap();
    assert_eq!(icon.size.width, large.size.height);
    click(cx, "control-Disabled");
    click(cx, "example-button-0");
    gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
    click(cx, "reset-preview");
    assert_eq!(cx.debug_bounds("example-button-0").unwrap(), button);
    click(cx, "example-button-0");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.actions.len(), 1));
}
