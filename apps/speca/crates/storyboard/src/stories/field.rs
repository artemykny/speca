use super::input;
use crate::{Gallery, catalog::Story};
use components::{Button, Field, Icon, Input, Label, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Field",
    Icon::Pencil,
    "Validate a change name and show the result below the field.",
    render,
);

fn submit(gallery: &mut Gallery, name: &str, cx: &mut Context<Gallery>) {
    gallery.story.set("Submitted", 1);
    gallery.story.log(if name.trim().is_empty() {
        "Missing change name"
    } else {
        "Saved change name"
    });
    cx.notify();
}

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = input::focus(window, cx);
    let theme = gallery.theme;
    let name = input::value(gallery, cx);
    let submitted = gallery.story.enabled("Submitted");
    let invalid = submitted && name.trim().is_empty();
    let control = Input::new("name", name.clone())
        .invalid(invalid)
        .focus_handle(&focus)
        .on_change(input::change(cx))
        .on_submit(cx.listener(|gallery, name: &String, _, cx| submit(gallery, name, cx)))
        .render(theme, window, cx)
        .aria_label("Change name");
    let mut field = Field::new(
        "field",
        Label::new("Change name").for_control(&focus),
        control,
    )
    .description("Choose a name that describes the edit.");
    if invalid {
        field = field.error("Enter a change name.");
    }
    div()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_3()
        .child(field.render(theme))
        .child(
            div()
                .flex()
                .gap_2()
                .items_center()
                .justify_end()
                .when(submitted && !invalid, |s| {
                    s.child(
                        div()
                            .meta_text()
                            .min_w_0()
                            .flex_1()
                            .text_color(theme.muted_foreground)
                            .child(format!("Saved “{}”.", name.trim())),
                    )
                })
                .child(
                    Button::new("save", "Save name")
                        .on_click(cx.listener(|gallery, _, _, cx| {
                            let name = input::value(gallery, cx);
                            submit(gallery, &name, cx)
                        }))
                        .render(theme),
                ),
        )
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn deleting_nothing_preserves_a_validation_error(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Field");
    cx.simulate_keystrokes("shift-tab enter backspace delete");
    gallery.read_with(cx, |g, _| {
        assert!(g.story.enabled("Submitted"));
        assert_eq!(g.story.actions.len(), 1);
        assert_eq!(g.story.actions[0], "Missing change name");
    });
    cx.simulate_input("Draft");
    gallery.read_with(cx, |g, _| assert!(!g.story.enabled("Submitted")));
}
