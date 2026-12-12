use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Button, Empty, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Empty",
    Icon::Folder,
    "Offer a next step when a collection is empty.",
    render,
)
.controls(&[Control::Toggle("Created", false)]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    if gallery.story.enabled("Created") {
        return div()
            .w(px(448.))
            .border_1()
            .rounded_lg()
            .border_color(t.border)
            .p_6()
            .child("New draft created.")
            .into_any_element();
    }
    Empty::new("No changes yet")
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
        .border_1()
        .w(px(448.))
        .into_any_element()
}
