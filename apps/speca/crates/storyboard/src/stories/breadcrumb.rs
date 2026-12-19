use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Breadcrumb, Icon, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Breadcrumb",
    Icon::ChevronRight,
    "Navigate to a parent of the current page.",
    render,
)
.controls(&[Control::Choice(
    "Page",
    &["Workspace", "Changes", "Update navigation"],
    2,
)]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let pages = ["Workspace", "Changes", "Update navigation"];
    let selected = pages[gallery.story.value("Page")];
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Breadcrumb::new("path", pages)
                .on_select(cx.listener(move |gallery, index: &usize, _, cx| {
                    gallery.story.set("Page", *index);
                    gallery.story.log(format!("Selected {}", pages[*index]));
                    cx.notify();
                }))
                .render(t),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .aria_label(selected)
                .meta_text()
                .text_color(t.muted_foreground)
                .child(format!("Selected: {selected}")),
        )
        .into_any_element()
}
