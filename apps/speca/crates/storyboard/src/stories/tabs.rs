use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Tabs, TabsVariant, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

const LABELS: &[&str] = &["Overview", "Files", "History"];

pub(super) const STORY: Story = Story::component(
    "Tabs",
    Icon::Tabs,
    "Switch between related views in the same space.",
    render,
)
.controls(&[
    Control::Choice("Variant", &["Default", "Line"], 0),
    Control::Choice("Selected tab", LABELS, 0),
]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let selected = gallery.story.value("Selected tab");
    let variant = [TabsVariant::Default, TabsVariant::Line][gallery.story.value("Variant")];
    let content = [
        "Review the proposed navigation changes.",
        "No files have changed yet.",
        "No commits yet.",
    ];
    div()
        .w(px(288.))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .child(
            Tabs::new("example", LABELS, selected)
                .variant(variant)
                .on_select(cx.listener(|gallery, index: &usize, _, cx| {
                    gallery.story.set("Selected tab", *index);
                    gallery.story.log(format!("Selected {}", LABELS[*index]));
                    cx.notify();
                }))
                .render(gallery.theme)
                .aria_label("Change details"),
        )
        .child(div().px(px(10.)).ui_text().child(content[selected]))
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn arrow_keys_move_focus_without_changing_the_selected_tab(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery.expanded = true;
        gallery
    });
    cx.run_until_parked();
    let first = cx.debug_bounds("tab-0").unwrap();
    assert_eq!(
        first.size.height,
        px(components::Theme::SMALL_CONTROL_HEIGHT)
    );
    cx.simulate_click(first.center(), gpui::Modifiers::none());
    cx.simulate_keystrokes("left");
    assert_eq!(
        gallery.read_with(cx, |g, _| g.story.value("Selected tab")),
        0
    );
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    assert_eq!(
        gallery.read_with(cx, |g, _| g.story.value("Selected tab")),
        2
    );
}

#[cfg(test)]
#[gpui::test]
fn shift_tab_leaves_the_tab_list_after_an_arrow_key(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, "Tabs");
    let selected = cx.update(|window, cx| window.focused(cx).unwrap());
    cx.simulate_keystrokes("right shift-tab");
    assert!(!cx.update(|window, _| selected.is_focused(window)));
    cx.simulate_keystrokes("tab");
    assert!(cx.update(|window, _| selected.is_focused(window)));
}
