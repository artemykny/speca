use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Toggle, ToggleSize, ToggleVariant, UiText};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Toggle",
    Icon::TextB,
    "Turn a formatting option on or off.",
    render,
)
.controls(&[
    Control::Toggle("Pressed", false),
    Control::Toggle("Outline", true),
    Control::Choice("Size", &["Small", "Default", "Large"], 1),
    Control::Toggle("Disabled", false),
]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let bold = gallery.story.enabled("Pressed");
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(
            Toggle::new("bold", "Bold text", bold)
                .icon(Icon::TextB)
                .variant(if gallery.story.enabled("Outline") {
                    ToggleVariant::Outline
                } else {
                    ToggleVariant::Default
                })
                .size(
                    [ToggleSize::Small, ToggleSize::Default, ToggleSize::Large]
                        [gallery.story.value("Size")],
                )
                .disabled(gallery.story.enabled("Disabled"))
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.story.set("Pressed", usize::from(!bold));
                    gallery
                        .story
                        .log(if bold { "Normal weight" } else { "Bold" });
                    cx.notify();
                }))
                .render(t)
                .debug_selector(|| "bold-toggle".into()),
        )
        .child(
            div()
                .ui_text()
                .when(bold, |s| s.font_weight(FontWeight::BOLD))
                .child("Preview text"),
        )
        .into_any_element()
}
