use super::{input, radio_group::STATUSES};
use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Combobox, Icon, Label};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Combobox",
    Icon::Search,
    "Filter options as you type, then select or clear a status.",
    render,
)
.controls(&[
    Control::Toggle("Multiple", false),
    Control::Toggle("Disabled", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = input::focus(window, cx);
    let disabled = gallery.story.enabled("Disabled");
    let multiple = gallery.story.enabled("Multiple");
    let values = gallery.story.state::<Vec<usize>>(cx);
    let id = ("combo-status", values.entity_id());
    let selected = values.read(cx).clone();
    let mut combo = Combobox::new(id, STATUSES)
        .focus_handle(&focus)
        .disabled(disabled)
        .placeholder("Select a status")
        .empty("No status found.")
        .on_clear(cx.listener(|gallery, _, _, cx| {
            gallery
                .story
                .state::<Vec<usize>>(cx)
                .update(cx, |items, _| items.clear());
            gallery.story.log("Cleared statuses");
            cx.notify();
        }))
        .on_select(cx.listener(move |gallery, index: &usize, _, cx| {
            let removed = values.update(cx, |items, _| {
                if multiple && items.contains(index) {
                    items.retain(|i| i != index);
                    return true;
                }
                if !multiple {
                    items.clear();
                }
                items.push(*index);
                false
            });
            gallery.story.log(format!(
                "{} {}",
                if removed { "Removed" } else { "Selected" },
                STATUSES[*index]
            ));
            cx.notify();
        }));
    combo = if multiple {
        combo.chips(selected)
    } else {
        combo.selected(selected.first().copied())
    };
    div()
        .w(px(if multiple { 384. } else { 320. }).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Label::new("Change status")
                .for_control(&focus)
                .disabled(disabled)
                .render(gallery.theme),
        )
        .child(
            combo
                .render(gallery.theme, window, cx)
                .aria_label("Change status"),
        )
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn hover_select_and_clear_preserve_the_popup_state(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(window, cx);
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        gallery
    });
    cx.run_until_parked();
    let toggle = cx.debug_bounds("combobox-toggle").unwrap().center();
    let mods = gpui::Modifiers::none();
    cx.simulate_click(toggle, mods);
    let popup = cx.debug_bounds("picker-popup").unwrap();
    let first = gpui::point(popup.center().x, popup.top() + px(16.));
    cx.simulate_mouse_move(first, None, mods);
    cx.simulate_keystrokes("down enter");
    assert!(cx.debug_bounds("picker-popup").is_none());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Selected In review")
    });
    cx.simulate_click(toggle, mods);
    assert!(cx.debug_bounds("picker-popup").is_none());
    cx.simulate_click(toggle, mods);
    cx.simulate_click(popup.center(), mods);
    cx.simulate_click(toggle - gpui::point(px(80.), px(0.)), mods);
    cx.simulate_click(toggle, mods);
    assert!(cx.debug_bounds("picker-popup").is_some());
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Cleared statuses")
    });
}
