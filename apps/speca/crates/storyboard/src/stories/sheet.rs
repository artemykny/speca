use components::{ButtonVariant, Dialog, Icon, OverlaySide, Sheet};
use gpui::{AnyElement, Context, Window, div, prelude::*};

use super::dialog::trigger;
use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const SIDES: &[&str] = &["Top", "Right", "Bottom", "Left"];

pub(super) fn side(gallery: &Gallery) -> OverlaySide {
    [
        OverlaySide::Top,
        OverlaySide::Right,
        OverlaySide::Bottom,
        OverlaySide::Left,
    ][gallery.story.value("Side")]
}

pub(super) const STORY: Story = Story::component(
    "Sheet",
    Icon::PanelLeft,
    "Inspect a change in a panel along the window edge.",
    render,
)
.controls(&[
    Control::Choice("Side", SIDES, 1),
    Control::Toggle("Close button", true),
]);

pub(super) fn details(cx: &Context<Gallery>) -> Dialog {
    Dialog::new("details", "Change details")
        .description("Review the files included in this draft.")
        .body(
            div()
                .flex()
                .flex_col()
                .px_6()
                .py_4()
                .gap_2()
                .child("navigation.md")
                .child("search.md"),
        )
        .cancel("Close")
        .on_action(cx.listener(|gallery, _, _, cx| {
            gallery.story.set("Open", 0);
            gallery.story.log("Closed details");
            cx.notify();
        }))
}

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    trigger(gallery, cx, "Open sheet", ButtonVariant::Outline)
        .when(gallery.story.enabled("Open"), |s| {
            let dialog = details(cx).show_close(gallery.story.enabled("Close button"));
            s.child(
                Sheet::new(dialog)
                    .side(side(gallery))
                    .render(gallery.theme, window, cx),
            )
        })
        .into_any_element()
}
