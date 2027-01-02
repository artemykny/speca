use super::Host;
use components::{Avatar, HoverCard, Placement, UiText};
use gpui::{AnyElement, Context, FontWeight, Role, Window, div, prelude::*, px};

use super::sheet::side;

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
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
        .pinned(host.enabled("Pin open"))
        .placement(Placement {
            align_offset: 4.,
            ..Placement::new(side(host))
        })
        .render(t, window, cx)
        .into_any_element()
}
