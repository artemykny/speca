use super::input;
use crate::{Story, previews::Host};
use components::{Dialog, Icon, Input, Label};
use gpui::{div, prelude::*};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Dialog",
    Icon::Plus,
    "A titled form with a close button and two footer actions.",
    { close_button: true, disabled: false },
    |host, window, cx| {
        let t = host.theme();
        let focus = input::focus(window, cx);
        let field = Input::new("dialog-name", "Update navigation")
            .focus_handle(&focus)
            .render(t, window, cx)
            .aria_label("Name");
        Dialog::new("create-change", "Create change")
            .inline()
            .description("Give the change a name.")
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Label::new("Name").for_control(&focus).render(t))
                    .child(field),
            )
            .show_close(close_button)
            .cancel("Cancel")
            .confirm("Create change")
            .confirm_disabled(disabled)
            .render(t, window, cx)
    },
)
.passive();

#[cfg(all(test, debug_assertions))]
mod tests;
