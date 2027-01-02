use crate::{Story, previews::Host};
use components::{Icon, Skeleton};
use gpui::{Role, div, prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Skeleton",
    Icon::Layers,
    "Reserve space for content while it loads.",
    {
        avatar_size: number(32, 16, 96),
        avatar_radius: number(16, 0, 48),
        title_percent: number(65, 0, 100),
    },
    |host, window, _| {
        let t = host.theme();
        let size = avatar_size as f32;
        div()
            .id("placeholder")
            .role(Role::Status)
            .aria_label("Loading change")
            .flex()
            .w(px(384.).min(window.viewport_size().width * 0.85))
            .max_w_full()
            .items_center()
            .gap_2()
            .child(Skeleton::new("avatar", size, size).radius(avatar_radius as f32).render(t))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .flex_col()
                    .gap_2()
                    .child(Skeleton::relative("title", title_percent as f32 / 100., 12.).render(t))
                    .child(Skeleton::relative("description", 1., 10.).render(t)),
            )
    },
)
.passive();
