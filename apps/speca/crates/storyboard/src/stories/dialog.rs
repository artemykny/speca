use components::{Button, ButtonVariant, Dialog, DialogAction, Icon, Input, Label};
use gpui::{AnyElement, Context, Div, Role, Window, div, prelude::*};

use crate::{
    Gallery,
    catalog::{Control, Story},
};

pub(super) const STORY: Story = Story::component(
    "Dialog",
    Icon::Plus,
    "Name a change and submit it with Enter.",
    render,
)
.controls(&[
    Control::Toggle("Close button", true),
    Control::Toggle("Disabled", false),
]);

pub(super) fn trigger(
    gallery: &Gallery,
    cx: &Context<Gallery>,
    label: &'static str,
    variant: ButtonVariant,
) -> Div {
    div().flex().flex_col().gap_4().child(
        Button::new("open", label)
            .popup_trigger()
            .variant(variant)
            .expanded(gallery.story.enabled("Open"))
            .disabled(gallery.story.enabled("Disabled"))
            .on_click(cx.listener(move |gallery, _, _, cx| {
                gallery.story.set("Open", 1);
                gallery.story.log(label);
                cx.notify();
            }))
            .render(gallery.theme)
            .debug_selector(|| "dialog-trigger".into()),
    )
}

#[derive(Default)]
struct Draft {
    name: String,
    created: String,
}

fn finish(gallery: &mut Gallery, action: DialogAction, cx: &mut Context<Gallery>) {
    if action == DialogAction::Confirm {
        let draft = gallery.story.state::<Draft>(cx);
        let name = draft.read(cx).name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        gallery.story.log(format!("Created “{name}”"));
        draft.update(cx, |draft, _| {
            draft.name.clear();
            draft.created = name;
        });
    } else {
        gallery.story.log("Cancelled");
    }
    gallery.story.set("Open", 0);
    cx.notify();
}

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let theme = gallery.theme;
    let draft = gallery.story.state::<Draft>(cx);
    let status = draft.read(cx).created.clone();
    trigger(gallery, cx, "Create change", ButtonVariant::Default)
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .text_color(theme.muted_foreground)
                .when(!status.is_empty(), |s| {
                    s.child(format!("Created “{status}”."))
                }),
        )
        .when(gallery.story.enabled("Open"), |s| {
            let name = draft.read(cx).name.clone();
            let focus = window
                .use_state(cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
                .read(cx)
                .clone();
            let field = Input::new("dialog-name", name.clone())
                .placeholder("Update navigation")
                .focus_handle(&focus)
                .on_change(cx.listener(move |_, value: &String, _, cx| {
                    draft.update(cx, |draft, _| draft.name.clone_from(value));
                    cx.notify();
                }))
                .render(theme, window, cx)
                .aria_label("Name");
            s.child(
                Dialog::new("create-change", "Create change")
                    .content_gap(16.)
                    .description("Give the change a name. This example keeps it in memory.")
                    .body(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(Label::new("Name").for_control(&focus).render(theme))
                            .child(field),
                    )
                    .show_close(gallery.story.enabled("Close button"))
                    .cancel("Cancel")
                    .confirm("Create change")
                    .confirm_on_enter(&focus)
                    .confirm_disabled(name.trim().is_empty())
                    .on_action(cx.listener(|gallery, action, _, cx| finish(gallery, *action, cx)))
                    .render(theme, window, cx),
            )
        })
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::{
        catalog::StoryState,
        stories::{alert_dialog, drawer, sheet},
    };
    use gpui::{Modifiers, TestAppContext, point, px, size};

    #[gpui::test]
    fn panel_bounds_match_the_design_system(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(Gallery::new);
        cx.simulate_resize(size(px(820.), px(602.)));
        for (story, x, y, width, height) in [
            (&alert_dialog::STORY, 186., 220., 448., 162.),
            (&drawer::STORY, 8., 394., 804., 200.),
            (&sheet::STORY, 436., 0., 384., 602.),
        ] {
            gallery.update(cx, |gallery, cx| {
                gallery.story = StoryState::new(story, 0);
                gallery.story.set("Open", 1);
                cx.notify();
            });
            cx.run_until_parked();
            cx.executor()
                .advance_clock(std::time::Duration::from_secs(1));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
            let panel = cx.debug_bounds("dialog-panel").unwrap();
            assert_eq!(panel.size, size(px(width), px(height)), "{}", story.name);
            assert!(
                (panel.left() - px(x)).abs() <= px(0.5),
                "{} {panel:?}",
                story.name
            );
            assert!(
                (panel.top() - px(y)).abs() <= px(0.5),
                "{} {panel:?}",
                story.name
            );
        }
    }

    #[gpui::test]
    fn opening_focuses_the_input_and_accepts_a_nonempty_name(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(Gallery::new);
        gallery.update(cx, |gallery, cx| {
            gallery.story = StoryState::new(&STORY, 0);
            cx.notify();
        });
        cx.run_until_parked();
        let trigger = cx.debug_bounds("dialog-trigger").unwrap();
        cx.simulate_click(trigger.center(), Modifiers::none());
        cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(
            cx.debug_bounds("dialog-panel").unwrap().size.width,
            px(448.)
        );
        cx.simulate_keystrokes("enter");
        assert!(gallery.read_with(cx, |gallery, _| gallery.story.enabled("Open")));
        cx.simulate_input("Review");
        cx.simulate_keystrokes("enter");
        gallery.read_with(cx, |gallery, _| {
            assert!(!gallery.story.enabled("Open"));
            assert_eq!(gallery.story.actions.front().unwrap(), "Created “Review”");
        });
    }

    #[gpui::test]
    fn alert_ignores_the_backdrop_and_returns_focus_on_escape(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(Gallery::new);
        gallery.update(cx, |gallery, cx| {
            gallery.story = StoryState::new(&alert_dialog::STORY, 0);
            cx.notify();
        });
        cx.run_until_parked();
        let trigger = cx.debug_bounds("dialog-trigger").unwrap();
        cx.simulate_click(trigger.center(), Modifiers::none());
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.simulate_click(point(px(80.), px(90.)), Modifiers::none());
        assert!(gallery.read_with(cx, |g, _| g.story.enabled("Open")));
        cx.simulate_keystrokes("escape");
        assert!(!gallery.read_with(cx, |g, _| g.story.enabled("Open")));
        let enter = |cx: &mut gpui::VisualTestContext| {
            cx.simulate_keystrokes("enter");
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
            });
        };
        enter(cx);
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.simulate_keystrokes("tab");
        enter(cx);
        assert!(gallery.read_with(cx, |g, _| g.story.enabled("Discarded")));
    }
}
