use crate::{Story, previews::Host};
use components::{AspectRatio, Icon, UiText};
use gpui::{prelude::*, px};
use storyboard::component;

const RATIOS: &[&str] = &["16:9", "4:3", "1:1"];

pub(super) const STORY: Story = component!(
    "Aspect ratio",
    Icon::Expand,
    "Preserve the proportions of a preview as its width changes.",
    { ratio: choice(RATIOS, 0) },
    |host, _, _| {
        let t = host.theme();
        AspectRatio::new([16. / 9., 4. / 3., 1.][ratio])
            .render()
            .w(px(448.))
            .max_w_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .bg(t.muted)
            .ui_text()
            .text_color(t.muted_foreground)
            .child(format!("{} preview", RATIOS[ratio]))
    },
)
.passive();
