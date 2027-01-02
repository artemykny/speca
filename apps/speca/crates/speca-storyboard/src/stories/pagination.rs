use crate::{Story, previews::Host};
use components::{Icon, Pagination, UiText};
use gpui::{Role, div, prelude::*};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Pagination",
    Icon::More,
    "Choose a page or step through the results.",
    { long_list: false, compact: false },
    |host, _, cx| {
        let t = host.theme();
        let count = if long_list { 24 } else { 3 };
        let page = (host.value("Page") + 1).min(count);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(
                Pagination::new("pages", page, count)
                    .compact(compact)
                    .on_select(cx.listener(|host, index: &usize, _, cx| {
                        host.set("Page", index - 1);
                        host.log(format!("Page {index}"));
                        cx.notify();
                    }))
                    .render(t),
            )
            .child(
                div()
                    .id("status")
                    .role(Role::Status)
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child(format!("Page {page} of {count}")),
            )
    },
);
