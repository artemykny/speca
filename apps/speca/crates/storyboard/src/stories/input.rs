use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Input, TextInput};
use gpui::{AnyElement, Context, FocusHandle, Window, div, prelude::*, px};

pub(super) const STATES: &[Control] = &[
    Control::Toggle("Disabled", false),
    Control::Toggle("Invalid", false),
];

pub(super) const STORY: Story =
    Story::component("Input", Icon::Type, "Enter a single line of text.", render).controls(STATES);

pub(super) fn focus(window: &mut Window, cx: &mut Context<Gallery>) -> FocusHandle {
    window
        .use_keyed_state("label-focus", cx, |_, cx| {
            cx.focus_handle().tab_index(0).tab_stop(true)
        })
        .read(cx)
        .clone()
}

pub(super) fn change(
    cx: &Context<Gallery>,
) -> impl Fn(&String, &mut Window, &mut gpui::App) + 'static {
    cx.listener(|gallery, text: &String, _, cx| {
        gallery
            .story
            .state::<Option<String>>(cx)
            .update(cx, |value, _| *value = Some(text.clone()));
        gallery.story.set("Submitted", 0);
        gallery
            .story
            .log(format!("Edited · {} characters", text.chars().count()));
        cx.notify();
    })
}

pub(super) fn value(gallery: &Gallery, cx: &mut Context<Gallery>) -> String {
    gallery
        .story
        .state::<Option<String>>(cx)
        .read(cx)
        .clone()
        .unwrap_or_default()
}

pub(super) fn description<const MULTILINE: bool>(
    gallery: &Gallery,
    cx: &mut Context<Gallery>,
) -> TextInput<MULTILINE> {
    let invalid = gallery.story.enabled("Invalid");
    let value = gallery
        .story
        .state::<Option<String>>(cx)
        .read(cx)
        .clone()
        .unwrap_or_else(|| {
            if invalid {
                "Incomplete description".to_owned()
            } else {
                String::new()
            }
        });
    TextInput::new("description", value)
        .disabled(gallery.story.enabled("Disabled"))
        .invalid(invalid)
        .placeholder("Describe the change")
        .on_change(change(cx))
}

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let input: Input = description(gallery, cx);
    div()
        .w(px(288.))
        .child(
            input
                .on_submit(cx.listener(|gallery, value: &String, _, cx| {
                    gallery.story.log(format!("Submitted “{value}”"));
                    cx.notify();
                }))
                .render(gallery.theme, window, cx)
                .aria_label("Change description"),
        )
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn keyboard_refocus_selects_the_existing_input(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input");
    cx.simulate_input("Previous");
    cx.simulate_keystrokes("tab shift-tab");
    cx.simulate_input("Replacement");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Submitted “Replacement”");
    });
}

#[cfg(test)]
#[gpui::test]
fn word_shortcuts_preserve_neighboring_text(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input");
    cx.simulate_input("Keep café");
    cx.simulate_keystrokes("ctrl-shift-left");
    cx.simulate_input("this");
    cx.simulate_keystrokes("home alt-shift-right");
    cx.simulate_input("Save");
    gallery.update(cx, |g, cx| assert_eq!(value(g, cx), "Save this"));
}
