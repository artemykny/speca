use components::{Button, ButtonVariant, Icon, Input, Label, OverlayAlign, Placement, Popover};
use gpui::{AnyElement, Context, Window, div, prelude::*};

use super::sheet::{SIDES, side};
use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const STORY: Story = Story::component(
    "Popover",
    Icon::Pencil,
    "Edit a change name beside its trigger.",
    render,
)
.controls(&[
    Control::Choice("Side", SIDES, 2),
    Control::Choice("Align", &["Start", "Center", "End"], 1),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let value = gallery.story.state::<Option<String>>(cx);
    let name = value
        .read(cx)
        .clone()
        .unwrap_or_else(|| "Update navigation".to_owned());
    let focus = window
        .use_state(cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
        .read(cx)
        .clone();
    let trigger = Button::new("edit", "Edit change name")
        .popup_trigger()
        .variant(ButtonVariant::Outline)
        .render(t)
        .debug_selector(|| "popover-trigger".into());
    let content = div()
        .flex()
        .flex_col()
        .gap_2()
        .child(Label::new("Name").for_control(&focus).render(t))
        .child(
            Input::new("popover-name", name)
                .focus_handle(&focus)
                .on_change(cx.listener(move |gallery, text: &String, _, cx| {
                    value.update(cx, |value, _| *value = Some(text.clone()));
                    gallery.story.log(format!("Name changed to “{text}”"));
                    cx.notify();
                }))
                .render(t, window, cx)
                .aria_label("Name"),
        );
    let align = [OverlayAlign::Start, OverlayAlign::Center, OverlayAlign::End]
        [gallery.story.value("Align")];
    Popover::new("edit-name", trigger, content)
        .header("Change name", "Choose a descriptive name for this draft.")
        .placement(Placement {
            align,
            ..Placement::new(side(gallery))
        })
        .render(t, window, cx)
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn edit_then_escape_preserves_the_field_and_hides_the_popover(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.story = crate::catalog::StoryState::new(&STORY, 0);
        cx.notify();
    });
    cx.run_until_parked();
    let trigger = cx.debug_bounds("popover-trigger").unwrap();
    cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    cx.update(|window, cx| window.simulate_next_frame(cx));
    let popup = cx.debug_bounds("popover").unwrap();
    assert_eq!(popup.top(), trigger.bottom() + gpui::px(4.));
    assert_eq!(popup.size, gpui::size(gpui::px(288.), gpui::px(161.)));
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Review");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("popover").is_none());
    gallery.update(cx, |gallery, cx| {
        let value = gallery.story.state::<Option<String>>(cx);
        assert_eq!(value.read(cx).as_deref(), Some("Review"));
    });
}
