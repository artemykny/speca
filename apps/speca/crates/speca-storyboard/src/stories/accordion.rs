use crate::{Story, previews::Host};
use components::{Accordion, AccordionItem, Icon};
use gpui::{prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Accordion",
    Icon::Layers,
    "Expand a section to read its answer.",
    {
        section: choice(&["Changes", "Review", "None"], 0),
        trigger_padding_y: number(3, 0, 20),
        disable_second: false,
    },
    |host, _, cx| {
        let labels = ["What is a change?", "How do I review edits?"];
        Accordion::new("questions")
            .trigger_padding_y(trigger_padding_y as f32)
            .item(
                AccordionItem::new(
                    labels[0],
                    "A named set of edits that you can review together.",
                )
                .open(section == 0),
            )
            .item(
                AccordionItem::new(
                    labels[1],
                    "Open a change and compare its files before approving it.",
                )
                .open(section == 1)
                .disabled(disable_second),
            )
            .on_toggle(cx.listener(move |host, index: &usize, _, cx| {
                let close = *index == section;
                host.set("Section", if close { 2 } else { *index });
                host.log(format!(
                    "{} {}",
                    if close { "Closed" } else { "Opened" },
                    labels[*index]
                ));
                cx.notify();
            }))
            .render(host.theme())
            .w(px(448.))
    },
);

#[cfg(test)]
mod tests;
