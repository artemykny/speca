use super::input;
use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Label, Select};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

const STATUSES: [&str; 3] = ["Draft", "In review", "Completed"];
pub(super) const STORY: Story = Story::component(
    "Select",
    Icon::ChevronDown,
    "Choose a change status from a list.",
    render,
)
.controls(&[
    Control::Choice("Status", &STATUSES, 0),
    Control::Toggle("Small", false),
    Control::Toggle("Disabled", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = input::focus(window, cx);
    let disabled = gallery.story.enabled("Disabled");
    let id = ("status", gallery.story.state::<()>(cx).entity_id());
    let label = Label::new("Status");
    let label = if disabled {
        label
    } else {
        label.for_control(&focus)
    };
    div()
        .w(px(224.))
        .flex()
        .flex_col()
        .gap_2()
        .child(label.render(gallery.theme))
        .child(
            Select::new(id, STATUSES)
                .selected(gallery.story.value("Status"))
                .focus_handle(&focus)
                .small(gallery.story.enabled("Small"))
                .disabled(disabled)
                .on_select(cx.listener(|gallery, index: &usize, _, cx| {
                    gallery.story.set("Status", *index);
                    gallery.story.log(format!("Selected {}", STATUSES[*index]));
                    cx.notify();
                }))
                .render(gallery.theme, window, cx)
                .debug_selector(|| "status-select".into())
                .aria_label("Status"),
        )
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn arrows_stop_at_the_ends_of_the_list(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.simulate_keystrokes("down end down enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), 2);
    cx.simulate_keystrokes("down home up enter");
    assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), 0);
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn popup_keeps_the_trigger_visible_and_insets_every_option(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, size};
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    for (height, small, above) in [(780., 0, false), (200., 1, true)] {
        let row_height = if small == 1 { 24. } else { 28. };
        cx.simulate_resize(size(px(820.), px(height)));
        gallery.update(cx, |g, cx| {
            g.story.set("Small", small);
            cx.notify();
        });
        cx.run_until_parked();
        for (index, selector) in ["picker-option-0", "picker-option-1", "picker-option-2"]
            .into_iter()
            .enumerate()
        {
            let trigger = cx.debug_bounds("status-select").unwrap();
            assert_eq!(trigger.size.height, px(if small == 1 { 28. } else { 32. }));
            cx.simulate_click(trigger.center(), Modifiers::none());
            let popup = cx.debug_bounds("picker-popup").unwrap();
            assert_eq!(popup.left(), trigger.left());
            assert_eq!(
                popup.size,
                size(trigger.size.width, px(8. + 3. * row_height))
            );
            if above {
                assert_eq!(popup.bottom(), trigger.top() - px(4.));
            } else {
                assert_eq!(popup.top(), trigger.bottom() + px(4.));
            }
            let option = cx.debug_bounds(selector).unwrap();
            assert_eq!(option.left(), popup.left() + px(4.));
            assert_eq!(option.right(), popup.right() - px(4.));
            assert_eq!(
                option.top(),
                popup.top() + px(4. + index as f32 * row_height)
            );
            assert_eq!(option.size.height, px(row_height));
            cx.simulate_click(option.center(), Modifiers::none());
            assert!(cx.debug_bounds("picker-popup").is_none());
            assert_eq!(gallery.read_with(cx, |g, _| g.story.value("Status")), index);
        }
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn popup_follows_its_trigger_when_the_window_shrinks(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, STORY.name);
    cx.simulate_keystrokes("down");
    cx.simulate_resize(gpui::size(px(740.), px(220.)));
    cx.run_until_parked();
    cx.update(|window, cx| window.simulate_next_frame(cx));
    let trigger = cx.debug_bounds("status-select").unwrap();
    let popup = cx.debug_bounds("picker-popup").unwrap();
    assert_eq!(popup.left(), trigger.left());
    assert_eq!(popup.bottom(), trigger.top() - px(4.));
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn long_lists_keep_the_trigger_and_selected_option_visible(cx: &mut gpui::TestAppContext) {
    use components::{Combobox, NativeSelect, Theme};
    use gpui::{Modifiers, size};

    struct Pickers(Theme);
    impl Render for Pickers {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let items = || (0..10).map(|i| format!("Option {i}"));
            let select = Select::new("basic", items())
                .selected(9)
                .render(self.0, w, cx);
            let native = NativeSelect::new("native", items())
                .selected(9)
                .render(self.0, w, cx);
            let combo = Combobox::new("combo", items())
                .selected(9)
                .render(self.0, w, cx);
            div()
                .size_full()
                .flex()
                .items_center()
                .gap_4()
                .child(select.w(px(200.)).debug_selector(|| "basic".into()))
                .child(native.w(px(200.)).debug_selector(|| "native".into()))
                .child(combo.w(px(200.)).debug_selector(|| "combo".into()))
        }
    }

    for theme in [Theme::light(), Theme::dark()] {
        let (_, cx) = cx.add_window_view(|_, _| Pickers(theme));
        cx.simulate_resize(size(px(820.), px(320.)));
        cx.run_until_parked();
        for (name, gap) in [("basic", 4.), ("native", 4.), ("combo", 6.)] {
            let trigger = cx.debug_bounds(name).unwrap();
            cx.simulate_click(trigger.center(), Modifiers::none());
            let popup = cx.debug_bounds("picker-popup").unwrap();
            assert_eq!(popup.top(), trigger.bottom() + px(gap));
            assert!(popup.bottom() <= px(320.));
            assert!(cx.debug_bounds("picker-option-9").unwrap().bottom() <= popup.bottom());
            if name != "combo" {
                cx.simulate_keystrokes("home escape enter");
                assert!(cx.debug_bounds("picker-option-9").unwrap().bottom() <= popup.bottom());
            }
            cx.simulate_keystrokes("escape");
        }
    }
}
