use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Orientation, Separator, Theme, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Separator",
    Icon::Minus,
    "Separate adjacent sections with a rule.",
    render,
)
.controls(&[Control::Toggle("Vertical", false)])
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let vertical = gallery.story.enabled("Vertical");
    div()
        .flex()
        .ui_text()
        .gap_3()
        .when_else(
            vertical,
            |s| s.h(px(Theme::CONTROL_HEIGHT)).items_center(),
            |s| s.flex_col().w(px(288.)),
        )
        .child("Change details")
        .child(
            Separator::new()
                .orientation(if vertical {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                })
                .render(t),
        )
        .child(
            div()
                .text_color(t.muted_foreground)
                .child("Files and history"),
        )
        .into_any_element()
}
