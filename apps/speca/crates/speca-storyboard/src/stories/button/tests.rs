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
