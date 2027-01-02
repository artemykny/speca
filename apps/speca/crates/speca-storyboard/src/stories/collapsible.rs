use crate::{Story, previews::Host};
use components::{Collapsible, Icon, Item};
use gpui::{div, prelude::*, px};
use storyboard::{component, mock};

pub(super) const STORY: Story = component!(
    "Collapsible",
    Icon::ChevronDown,
    "Show or hide a list of changed files.",
    { expanded: false },
    |host, _, cx| {
        let t = host.theme();

        Collapsible::new("files", "Changed files", expanded)
            .content(
                div()
                    .debug_selector(|| "changed-files".into())
                    .flex()
                    .flex_col()
                    .text_color(t.foreground)
                    .children(["navigation.md", "search.md", "settings.md"].map(|file| {
                        Item::compact(file, Icon::FileText, t.muted_foreground)
                            .render(t)
                            .px_0()
                    })),
            )
            .on_change(mock!(cx, on_change => set(expanded)))
            .render(t)
            .w(px(384.))
    },
);

#[cfg(all(test, debug_assertions))]
mod tests;
