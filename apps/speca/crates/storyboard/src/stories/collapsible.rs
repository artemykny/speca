use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Collapsible, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Collapsible",
    Icon::ChevronDown,
    "Show or hide a list of changed files.",
    render,
)
.controls(&[Control::Toggle("Expanded", false)]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    Collapsible::new("files", "Changed files", gallery.story.enabled("Expanded"))
        .content(
            div()
                .debug_selector(|| "changed-files".into())
                .flex()
                .flex_col()
                .text_color(t.foreground)
                .children(["navigation.md", "search.md", "settings.md"].map(|file| {
                    div()
                        .flex()
                        .items_center()
                        .h(px(22.))
                        .gap(px(6.))
                        .child(Icon::FileText.render(14., t.muted_foreground))
                        .child(file)
                })),
        )
        .on_change(cx.listener(|gallery, expanded: &bool, _, cx| {
            gallery.story.set("Expanded", usize::from(*expanded));
            gallery.story.log(if *expanded {
                "Show files"
            } else {
                "Hide files"
            });
            cx.notify();
        }))
        .render(t)
        .w(px(384.))
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn keyboard_toggles_the_file_list(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    assert!(cx.debug_bounds("changed-files").is_none());
    for (key, visible) in [("enter", true), ("space", false)] {
        cx.simulate_keystrokes(key);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        });
        assert_eq!(cx.debug_bounds("changed-files").is_some(), visible);
    }
}
