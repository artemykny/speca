use crate::{Gallery, catalog::Story};
use components::{Icon, Skeleton};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Skeleton",
    Icon::Layers,
    "Reserve space for content while it loads.",
    render,
)
.passive();

fn render(gallery: &Gallery, window: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    div()
        .id("placeholder")
        .role(Role::Status)
        .aria_label("Loading change")
        .flex()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .items_center()
        .gap_2()
        .child(Skeleton::new("avatar", 32., 32.).radius(16.).render(t))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .flex_col()
                .gap_2()
                .child(Skeleton::relative("title", 0.65, 12.).render(t))
                .child(Skeleton::relative("description", 1., 10.).render(t)),
        )
        .into_any_element()
}
