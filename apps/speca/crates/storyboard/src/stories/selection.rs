use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Checkbox, Icon, Switch, SwitchSize, UiText};
use gpui::{AnyElement, ClickEvent, Context, Window, div, prelude::*, px};

pub(super) const CHECKBOX: Story = Story::component(
    "Checkbox",
    Icon::Checkbox,
    "Include or exclude an item from a selection.",
    checkbox,
)
.controls(&[
    Control::Toggle("Checked", false),
    Control::Toggle("Disabled", false),
    Control::Toggle("Invalid", false),
    Control::Toggle("Inverted", false),
]);

pub(super) const SWITCH: Story = Story::component(
    "Switch",
    Icon::Toggle,
    "Turn a setting on or off immediately.",
    switch,
)
.controls(&[
    Control::Choice("Size", &["Default", "Small"], 0),
    Control::Toggle("Checked", false),
    Control::Toggle("Disabled", false),
    Control::Toggle("Invalid", false),
]);

fn toggle(gallery: &mut Gallery, _: &ClickEvent, _: &mut Window, cx: &mut Context<Gallery>) {
    let checked = !gallery.story.enabled("Checked");
    gallery.story.set("Checked", checked.into());
    gallery
        .story
        .log(if checked { "Checked" } else { "Unchecked" });
    cx.notify();
}

fn checkbox(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    Checkbox::new(
        "include",
        "Include dependencies",
        gallery.story.enabled("Checked"),
    )
    .inverted(gallery.story.enabled("Inverted"))
    .disabled(gallery.story.enabled("Disabled"))
    .invalid(gallery.story.enabled("Invalid"))
    .on_click(cx.listener(toggle))
    .render(gallery.theme)
    .debug_selector(|| "include-dependencies".into())
    .into_any_element()
}

fn switch(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = super::input::focus(window, cx);
    let disabled = gallery.story.enabled("Disabled");
    let action = || {
        let focus = focus.clone();
        cx.listener(move |gallery, event, window, cx| {
            window.focus(&focus, cx);
            toggle(gallery, event, window, cx);
            cx.stop_propagation();
        })
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .ui_text()
        .line_height(px(16.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(
            Switch::new("completed", gallery.story.enabled("Checked"))
                .size([SwitchSize::Default, SwitchSize::Small][gallery.story.value("Size")])
                .disabled(disabled)
                .invalid(gallery.story.enabled("Invalid"))
                .on_click(action())
                .render(gallery.theme)
                .debug_selector(|| "completed-switch".into())
                .when(!disabled, |s| s.track_focus(&focus))
                .aria_label("Show completed changes"),
        )
        .child(
            div()
                .id("switch-label")
                .when(!disabled, |s| s.cursor_pointer().on_click(action()))
                .child("Show completed changes"),
        )
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn extended_switch_target_and_label_preserve_keyboard_control(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Switch");
    let bounds = cx.debug_bounds("completed-switch").unwrap();
    for x in [bounds.left() - px(6.), bounds.right() + px(26.)] {
        cx.simulate_click(gpui::point(x, bounds.center().y), gpui::Modifiers::none());
        gallery.read_with(cx, |g, _| assert!(g.story.enabled("Checked")));
        cx.simulate_keystrokes("space");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").unwrap(),
        });
        gallery.read_with(cx, |g, _| assert!(!g.story.enabled("Checked")));
    }
    gallery.read_with(cx, |g, _| assert_eq!(g.story.actions.len(), 4));
}
