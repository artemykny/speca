use components::{Avatar, HoverCard, Icon, Placement};
use gpui::{AnyElement, Context, FontWeight, Role, Window, div, prelude::*, px};

use super::sheet::{SIDES, side};
use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const STORY: Story = Story::component(
    "Hover card",
    Icon::User,
    "Hover over the reviewer or focus the link to preview their profile.",
    render,
)
.controls(&[Control::Choice("Side", SIDES, 2)])
.passive();

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let trigger = div()
        .id("reviewer")
        .role(Role::Link)
        .tab_index(0)
        .line_height(px(17.))
        .border_b_1()
        .border_color(t.foreground)
        .cursor_pointer()
        .focus_visible(|s| s.text_color(t.ring).border_color(t.ring))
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
        .placement(Placement {
            align_offset: 4.,
            ..Placement::new(side(gallery))
        })
        .render(t, window, cx)
        .into_any_element()
}
