use crate::{Story, previews::Host};
use components::{Avatar, HoverCard, Icon, OverlaySide, Placement, UiText};
use gpui::{FontWeight, Role, div, prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Hover card",
    Icon::User,
    "A reviewer profile anchored to a name.",
    { pin_open: true, side: OverlaySide::Bottom },
    |host, window, cx| {
        let t = host.theme();
        let trigger = div()
            .id("reviewer")
            .debug_selector(|| "reviewer".into())
            .role(Role::Link)
            .tab_index(0)
            .ui_text()
            .border_b_1()
            .border_color(t.foreground)
            .cursor_pointer()
            .focus_visible(|s| {
                s.bg(t.background)
                    .rounded(px(2.))
                    .shadow(vec![t.focus_ring(0.5).spread_radius(px(2.))])
            })
            .child("Alex Lee");
        let card = div()
            .flex()
            .gap_3()
            .child(Avatar::new("AL").render(t))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .min_w_0()
                    .child(div().font_weight(FontWeight::MEDIUM).child("Alex Lee"))
                    .child(
                        div()
                            .text_color(t.muted_foreground)
                            .child("Reviewer for the navigation draft."),
                    ),
            );
        HoverCard::new("reviewer-card", trigger, card)
            .pinned(pin_open)
            .placement(Placement {
                align_offset: 4.,
                ..Placement::new(side)
            })
            .render(t, window, cx)
    },
)
.passive();

#[cfg(all(test, debug_assertions))]
mod tests;
