use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Pagination, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Pagination",
    Icon::More,
    "Choose a page or step through the results.",
    render,
)
.controls(&[
    Control::Toggle("Long list", false),
    Control::Toggle("Compact", false),
]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let count = if gallery.story.enabled("Long list") {
        24
    } else {
        3
    };
    let page = (gallery.story.value("Page") + 1).min(count);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(
            Pagination::new("pages", page, count)
                .compact(gallery.story.enabled("Compact"))
                .on_select(cx.listener(|gallery, index: &usize, _, cx| {
                    gallery.story.set("Page", index - 1);
                    gallery.story.log(format!("Page {index}"));
                    cx.notify();
                }))
                .render(t),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .meta_text()
                .text_color(t.muted_foreground)
                .child(format!("Page {page} of {count}")),
        )
        .into_any_element()
}
