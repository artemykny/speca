use super::input;
use crate::{Gallery, catalog::Story};
use components::{Icon, Input, Label};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Label",
    Icon::Type,
    "Click the label to focus its control.",
    render,
);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = input::focus(window, cx);
    div()
        .w(px(288.))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Label::new("Change name")
                .for_control(&focus)
                .render(gallery.theme)
                .debug_selector(|| "name-label".into()),
        )
        .child(
            Input::new("name", input::value(gallery, cx))
                .placeholder("Update navigation")
                .focus_handle(&focus)
                .on_change(input::change(cx))
                .render(gallery.theme, window, cx)
                .aria_label("Change name"),
        )
        .into_any_element()
}
