use super::input;
use crate::{Story, previews::Host};
use components::{Icon, Input, InputGroup, InputSize, Label};
use gpui::{div, prelude::*, px};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Input group",
    Icon::Search,
    "Combine text entry with an icon and a search action.",
    {
        size: InputSize::Default,
        value: text(""),
        placeholder: text("Navigation"),
        bordered: true,
        inline_end: slot(
            "Button" {
                "Label" => "Search",
                "Variant" => "Ghost",
                "Size" => "Extra small",
                "Muted" => "true",
            },
            "Badge",
            "None",
        ),
    },
    |host, window, cx| {
        let focus = input::focus(window, cx);
        let theme = host.theme();
        let editor = Input::new("query", value)
            .size(size)
            .focus_handle(&focus)
            .placeholder(placeholder)
            .on_change(mock!(cx, on_change => text(value)))
            .on_submit(input::submit(cx));
        let mut group = InputGroup::new("search-group", editor)
            .bordered(bordered)
            .inline_start(Icon::Search.render(16., theme.muted_foreground));
        if let Some(action) = inline_end {
            group = group.inline_end(div().mr(px(-4.)).child(action));
        }
        div()
            .w(px(384.).min(window.viewport_size().width * 0.85))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                Label::new("Search changes")
                    .for_control(&focus)
                    .render(theme),
            )
            .child(
                group
                    .render(theme, window, cx)
                    .debug_selector(|| "search-group".into())
                    .aria_label("Search changes"),
            )
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
