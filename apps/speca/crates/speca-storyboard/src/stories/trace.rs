use crate::{Story, previews::Host};
use components::{Icon, Trace, TraceLine, TraceStatus};
use gpui::{div, prelude::*, px};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Trace",
    Icon::Layers,
    "Expand a review step to inspect individual files.",
    { status: TraceStatus::Done, expanded: false },
    |host, window, cx| {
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
                        expanded,
                        details,
                        mock!(cx, on_change => set(expanded)),
                    ),
            )
            .line(TraceLine::new("Awaiting approval").status(TraceStatus::Pending))
            .render(host.theme())
            .w(px(448.).min(window.viewport_size().width * 0.85))
            .max_w_full()
    },
);
