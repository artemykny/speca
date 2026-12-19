use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Button, Empty, Icon, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Empty",
    Icon::Folder,
    "Offer a next step when a collection is empty.",
    render,
)
.controls(&[
    Control::Toggle("Created", false),
    Control::Toggle("Compact", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let width = px(448.).min(window.viewport_size().width * 0.85);

    if gallery.story.enabled("Created") {
        let status = "New draft created.";
        return div()
            .id("status")
            .role(Role::Status)
            .aria_label(status)
            .w(width)
            .ui_text()
            .text_center()
            .p_6()
            .child(status)
            .into_any_element();
    }
    Empty::new("No changes yet")
        .compact(gallery.story.enabled("Compact"))
        .description("Create a draft to start editing.")
        .icon(Icon::Folder)
        .content(
            Button::new("create", "Create draft")
                .on_click(cx.listener(|gallery, _, _, cx| {
                    gallery.story.set("Created", 1);
                    gallery.story.log("Created a draft");
                    cx.notify();
                }))
                .render(t),
        )
        .render(t)
        .w(width)
        .into_any_element()
}
