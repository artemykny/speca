use super::input;
use crate::{Gallery, catalog::Story};
use components::{Icon, Textarea};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Textarea",
    Icon::TextAlignLeft,
    "Write a description across multiple lines.",
    render,
)
.controls(input::STATES);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let area: Textarea = input::description(gallery, cx);
    div()
        .w(px(288.))
        .child(
            area.render(gallery.theme, window, cx)
                .aria_label("Change description"),
        )
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn command_arrows_only_select_the_current_line(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Textarea");
    cx.simulate_input("First\nSecond");
    cx.simulate_keystrokes("cmd-shift-left");
    cx.simulate_input("Last");
    gallery.update(cx, |g, cx| assert_eq!(input::value(g, cx), "First\nLast"));
    cx.simulate_keystrokes("cmd-up cmd-shift-right");
    cx.simulate_input("Start");
    gallery.update(cx, |g, cx| assert_eq!(input::value(g, cx), "Start\nLast"));

    cx.simulate_keystrokes("cmd-a");
    let paragraph = "Draft text ".repeat(8);
    cx.simulate_input(&paragraph);
    cx.simulate_keystrokes("cmd-shift-left backspace");
    gallery.update(cx, |g, cx| {
        let remaining = input::value(g, cx);
        assert!(paragraph.starts_with(&remaining));
        assert!(!remaining.is_empty() && remaining.len() < paragraph.len());
    });
}
