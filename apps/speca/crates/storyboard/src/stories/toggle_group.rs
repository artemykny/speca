use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Orientation, Toggle, ToggleGroup, ToggleVariant};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Toggle group",
    Icon::TextAlignCenter,
    "Choose an alignment and see its effect on the text.",
    render,
)
.controls(&[
    Control::Choice("Alignment", &["Left", "Center", "Right"], 0),
    Control::Toggle("Joined", false),
    Control::Toggle("Vertical", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let current = gallery.story.value("Alignment");
    let controls = [
        ("Align left", Icon::TextAlignLeft),
        ("Align center", Icon::TextAlignCenter),
        ("Align right", Icon::TextAlignRight),
    ];
    let group = ToggleGroup::new(
        "alignment",
        controls.into_iter().enumerate().map(|(i, (label, icon))| {
            Toggle::new(i, label, i == current)
                .icon(icon)
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.story.set("Alignment", i);
                    gallery.story.log(label);
                    cx.notify();
                }))
        }),
    );
    div()
        .flex()
        .flex_col()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .items_start()
        .gap_4()
        .child(
            group
                .variant(ToggleVariant::Outline)
                .orientation(if gallery.story.enabled("Vertical") {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                })
                .spacing(if gallery.story.enabled("Joined") {
                    0.
                } else {
                    8.
                })
                .render(t)
                .aria_label("Text alignment"),
        )
        .child(
            div()
                .w_full()
                .rounded(px(components::Theme::RADIUS_LG))
                .border_1()
                .border_color(t.border)
                .p_4()
                .when(current == 1, |s| s.text_center())
                .when(current == 2, |s| s.text_right())
                .child("Preview text"),
        )
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn arrow_keys_move_group_focus_before_activation(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Toggle group");
    cx.simulate_keystrokes("right");
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Alignment"), 0));
    cx.simulate_keystrokes("space");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").unwrap(),
    });
    gallery.update(cx, |g, cx| {
        assert_eq!(g.story.value("Alignment"), 1);
        g.story.set("Vertical", 1);
        cx.notify();
    });
    cx.simulate_keystrokes("down enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Alignment"), 2));
}
