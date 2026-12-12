use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Checkbox, Icon, Switch, SwitchSize};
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
    .disabled(gallery.story.enabled("Disabled"))
    .invalid(gallery.story.enabled("Invalid"))
    .on_click(cx.listener(toggle))
    .render(gallery.theme)
    .debug_selector(|| "include-dependencies".into())
    .into_any_element()
}

fn switch(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(14.))
        .line_height(px(14.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(
            Switch::new("completed", gallery.story.enabled("Checked"))
                .size([SwitchSize::Default, SwitchSize::Small][gallery.story.value("Size")])
                .disabled(gallery.story.enabled("Disabled"))
                .invalid(gallery.story.enabled("Invalid"))
                .on_click(cx.listener(toggle))
                .render(gallery.theme)
                .aria_label("Show completed changes"),
        )
        .child(
            div()
                .id("switch-label")
                .when(!gallery.story.enabled("Disabled"), |s| {
                    s.cursor_pointer().on_click(cx.listener(toggle))
                })
                .child("Show completed changes"),
        )
        .into_any_element()
}
