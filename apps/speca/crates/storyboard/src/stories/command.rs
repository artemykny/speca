use crate::{Gallery, catalog::Story};
use components::{Command, Icon, SelectOption, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Command",
    Icon::Keyboard,
    "Search workspace actions and run the highlighted command.",
    render,
);

const ACTIONS: [&str; 3] = ["Create change", "Open review", "View settings"];

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let options = ACTIONS.map(|label| SelectOption::new(label).group("Workspace"));
    let id = ("actions", gallery.story.state::<()>(cx).entity_id());
    let selected = gallery.story.value("Action").checked_sub(1);
    div()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Command::new(id, options)
                .placeholder("Search actions…")
                .empty("No actions found.")
                .on_select(cx.listener(|gallery, index: &usize, _, cx| {
                    gallery.story.set("Action", index + 1);
                    gallery.story.log(ACTIONS[*index]);
                    cx.notify();
                }))
                .render(gallery.theme, window, cx)
                .aria_label("Search actions"),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .meta_text()
                .text_color(gallery.theme.muted_foreground)
                .child(selected.map_or("Select an action.", |i| ACTIONS[i])),
        )
        .into_any_element()
}
