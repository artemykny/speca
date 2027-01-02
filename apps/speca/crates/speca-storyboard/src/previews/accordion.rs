use super::Host;
use components::{Accordion, AccordionItem};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let current = host.value("Section");
    let labels = ["What is a change?", "How do I review edits?"];
    Accordion::new("questions")
        .item(
            AccordionItem::new(
                labels[0],
                "A named set of edits that you can review together.",
            )
            .open(current == 0),
        )
        .item(
            AccordionItem::new(
                labels[1],
                "Open a change and compare its files before approving it.",
            )
            .open(current == 1)
            .disabled(host.enabled("Disable second")),
        )
        .on_toggle(cx.listener(move |host, index: &usize, _, cx| {
            let close = *index == current;
            host.set("Section", if close { 2 } else { *index });
            host.log(format!(
                "{} {}",
                if close { "Closed" } else { "Opened" },
                labels[*index]
            ));
            cx.notify();
        }))
        .render(t)
        .w(px(448.))
        .into_any_element()
}
