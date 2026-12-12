use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{AspectRatio, Icon};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Aspect ratio",
    Icon::Expand,
    "Preserve the proportions of a preview as its width changes.",
    render,
)
.controls(&[Control::Choice("Ratio", &["16:9", "4:3", "1:1"], 0)])
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let (label, ratio) =
        [("16:9", 16. / 9.), ("4:3", 4. / 3.), ("1:1", 1.)][gallery.story.value("Ratio")];
    AspectRatio::new(ratio)
        .render()
        .w(px(448.))
        .max_w_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .bg(t.muted)
        .text_size(px(16.))
        .line_height(px(24.))
        .text_color(t.muted_foreground)
        .child(format!("{label} preview"))
        .into_any_element()
}
