use super::Host;
use components::{Icon, Trace, TraceLine, TraceStatus};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let status = [
        TraceStatus::Done,
        TraceStatus::Running,
        TraceStatus::Error,
        TraceStatus::Pending,
    ][host.value("Status")];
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
                    host.enabled("Expanded"),
                    details,
                    cx.listener(|host, expanded: &bool, _, cx| {
                        host.set("Expanded", usize::from(*expanded));
                        host.log(if *expanded {
                            "Expanded review"
                        } else {
                            "Collapsed review"
                        });
                        cx.notify();
                    }),
                ),
        )
        .line(TraceLine::new("Awaiting approval").status(TraceStatus::Pending))
        .render(host.theme())
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .into_any_element()
}
