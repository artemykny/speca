use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Trace, TraceLine, TraceStatus};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Trace",
    Icon::Layers,
    "Expand a review step to inspect individual files.",
    render,
)
.controls(&[
    Control::Choice("Status", &["Done", "Running", "Error", "Pending"], 0),
    Control::Toggle("Expanded", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let status = [
        TraceStatus::Done,
        TraceStatus::Running,
        TraceStatus::Error,
        TraceStatus::Pending,
    ][gallery.story.value("Status")];
    let details = div()
        .flex()
        .flex_col()
        .gap_2()
        .line_height(px(20.))
        .children([
            "navigation.md — reviewed",
            "search.md — reviewed",
            "settings.md — pending",
        ]);
    Trace::new("review")
        .line(
            TraceLine::new("Files loaded")
                .icon(Icon::CheckCircle)
                .description("3 files"),
        )
        .line(
            TraceLine::new("Review changes")
                .icon(Icon::FileText)
                .status(status)
                .collapsible(
                    gallery.story.enabled("Expanded"),
                    details,
                    cx.listener(|gallery, expanded: &bool, _, cx| {
                        gallery.story.set("Expanded", usize::from(*expanded));
                        gallery.story.log(if *expanded {
                            "Expanded review"
                        } else {
                            "Collapsed review"
                        });
                        cx.notify();
                    }),
                ),
        )
        .line(TraceLine::new("Awaiting approval").status(TraceStatus::Pending))
        .render(gallery.theme)
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .into_any_element()
}
