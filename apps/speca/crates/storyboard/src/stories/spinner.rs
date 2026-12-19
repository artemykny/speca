use crate::{Gallery, catalog::Story};
use components::{Button, Icon, Spinner, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Spinner",
    Icon::Spinner,
    "Indicate that work is in progress.",
    render,
)
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .ui_text()
        .gap_4()
        .child(
            div()
                .id("loading")
                .role(Role::Status)
                .aria_label("Loading changes")
                .flex()
                .items_center()
                .gap_2()
                .child(Spinner::new().render(t))
                .child("Loading changes…"),
        )
        .child(
            Button::new("saving", "Saving")
                .disabled(true)
                .render(t)
                .flex_row_reverse()
                .child(Spinner::new().color(t.primary_foreground).render(t)),
        )
        .into_any_element()
}
