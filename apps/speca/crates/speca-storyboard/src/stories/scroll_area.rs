use crate::{Story, previews::Host};
use components::{Icon, ScrollArea, UiText};
use gpui::{FontWeight, div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Scroll area",
    Icon::ArrowDown,
    "Scroll through a list with the wheel, keyboard or scrollbar.",
    { height: number(256, 96, 512), title: text("Changed files") },
    |host, window, cx| {
        let t = host.theme();

        let handle = host.state::<gpui::ScrollHandle>(cx);
        let files = div()
            .p_2()
            .ui_text()
            .child(
                div()
                    .px(px(6.))
                    .py_1()
                    .meta_text()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.muted_foreground)
                    .child(title.clone()),
            )
            .children(FILES.iter().map(|&name| {
                div()
                    .flex()
                    .items_center()
                    .h(px(24.))
                    .px(px(6.))
                    .gap(px(6.))
                    .child(Icon::FileText.render(14., t.muted_foreground))
                    .child(div().min_w_0().truncate().child(name))
            }));
        ScrollArea::new("files", handle.read(cx))
            .child(files)
            .render(t, window, cx)
            .aria_label(title)
            .w(px(288.))
            .bg(t.sidebar)
            .h(px(height as f32))
            .max_h_full()
            .border_1()
            .border_color(t.border)
            .rounded_lg()
    },
)
.passive();

const FILES: &[&str] = &[
    "Cart",
    "Checkout",
    "Guest checkout",
    "Delivery options",
    "Payment rules",
    "Delivery area",
    "Orders",
    "Order emails",
    "Refunds",
    "Cart drawer",
    "Payment form",
    "Card selector",
    "Billing address",
    "Order total",
    "Inline errors",
    "Payment progress",
    "Receipt",
    "Component",
    "Design rule",
    "Feature",
    "Screen",
    "Specification",
    "brief.md",
];
