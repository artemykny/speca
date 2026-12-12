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
        .debug_selector(|| "reviewer".into())
        .role(Role::Link)
        .tab_index(0)
        .line_height(px(17.))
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
        .placement(Placement {
            align_offset: 4.,
            ..Placement::new(side(gallery))
        })
        .render(t, window, cx)
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn brief_hovers_cancel_and_the_card_stays_open_across_the_gap(cx: &mut gpui::TestAppContext) {
    use std::time::Duration;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("reviewer").unwrap();
    let outside = gpui::Point::default();
    let mods = gpui::Modifiers::none();
    let wait = |cx: &mut gpui::VisualTestContext, ms| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    };
    cx.simulate_mouse_move(trigger.center(), None, mods);
    wait(cx, 500);
    assert!(cx.debug_bounds("popover").is_none());
    cx.simulate_mouse_move(outside, None, mods);
    wait(cx, 300);
    assert!(cx.debug_bounds("popover").is_none());
    cx.simulate_mouse_move(trigger.center(), None, mods);
    wait(cx, 600);
    let popup = cx.debug_bounds("popover").unwrap();
    cx.simulate_mouse_move(
        gpui::point(trigger.center().x, trigger.bottom() + px(2.)),
        None,
        mods,
    );
    wait(cx, 200);
    cx.simulate_mouse_move(popup.center(), None, mods);
    wait(cx, 300);
    assert!(cx.debug_bounds("popover").is_some());
    cx.simulate_mouse_move(outside, None, mods);
    wait(cx, 300);
    assert!(cx.debug_bounds("popover").is_none());
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn keyboard_focus_shows_the_card_and_escape_dismisses_it(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("popover").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("popover").is_none());
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn keyboard_preview_closes_after_moving_and_clicking_outside(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("popover").is_some());
    let outside = gpui::point(px(34.), px(10.));
    cx.simulate_mouse_move(outside, None, gpui::Modifiers::none());
    cx.simulate_click(outside, gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("popover").is_none());
}
