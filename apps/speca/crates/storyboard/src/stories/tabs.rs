use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Tabs, TabsVariant};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

const LABELS: &[&str] = &["Overview", "Files", "History"];

pub(super) const STORY: Story = Story::component(
    "Tabs",
    Icon::Tabs,
    "Switch between related views in the same space.",
    render,
)
.controls(&[
    Control::Choice("Variant", &["Default", "Line"], 0),
    Control::Choice("Selected tab", LABELS, 0),
]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let selected = gallery.story.value("Selected tab");
    let variant = [TabsVariant::Default, TabsVariant::Line][gallery.story.value("Variant")];
    let content = [
        "Review the proposed navigation changes.",
        "No files have changed yet.",
        "No commits yet.",
    ];
    div()
        .w(px(288.))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .child(
            Tabs::new("example", LABELS, selected)
                .variant(variant)
                .on_select(cx.listener(|gallery, index: &usize, _, cx| {
                    gallery.story.set("Selected tab", *index);
                    gallery.story.log(format!("Selected {}", LABELS[*index]));
                    cx.notify();
                }))
                .render(gallery.theme)
                .aria_label("Change details"),
        )
        .child(div().py_4().child(content[selected]))
        .into_any_element()
}
