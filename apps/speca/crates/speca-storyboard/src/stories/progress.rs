use crate::{Story, previews::Host};
use components::{Icon, Progress};
use gpui::{prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Progress",
    Icon::Layers,
    "Show how much of a task is complete.",
    {
        label: text("Files reviewed"),
        progress: number(25, 0, 100),
        file_count: false,
    },
    |host, _, _| {
        let bar = Progress::new("review", progress as f32).label(label);
        let bar = if file_count {
            bar.value_text(format!("{} of 4", progress / 25))
        } else {
            bar.show_value(true)
        };
        bar.render(host.theme()).w(px(384.)).max_w_full()
    },
)
.passive();

#[cfg(all(test, debug_assertions))]
mod tests;
