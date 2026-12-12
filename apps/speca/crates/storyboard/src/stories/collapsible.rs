use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Collapsible, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Collapsible",
    Icon::ChevronDown,
    "Show or hide a list of changed files.",
    render,
)
.controls(&[Control::Toggle("Expanded", false)]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    Collapsible::new(
        "files",
        "Toggle changed files",
        gallery.story.enabled("Expanded"),
    )
    .content(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .rounded_lg()
            .border_1()
            .border_color(t.border)
            .p_4()
            .children(["navigation.md", "search.md", "settings.md"]),
    )
    .on_change(cx.listener(|gallery, expanded: &bool, _, cx| {
        gallery.story.set("Expanded", usize::from(*expanded));
        gallery.story.log(if *expanded {
            "Show files"
        } else {
            "Hide files"
        });
        cx.notify();
    }))
    .render(t)
    .w(px(384.))
    .into_any_element()
}
