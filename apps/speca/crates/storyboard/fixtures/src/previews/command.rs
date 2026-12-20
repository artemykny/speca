use super::Host;
use components::{Command, SelectOption, UiText};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

const ACTIONS: [&str; 3] = ["Create change", "Open review", "View settings"];

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let options = ACTIONS.map(|label| SelectOption::new(label).group("Workspace"));
    let id = ("actions", host.state::<()>(cx).entity_id());
    let selected = host.value("Action").checked_sub(1);
    div()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Command::new(id, options)
                .placeholder("Search actions…")
                .empty("No actions found.")
                .on_select(cx.listener(|host, index: &usize, _, cx| {
                    host.set("Action", index + 1);
                    host.log(ACTIONS[*index]);
                    cx.notify();
                }))
                .render(host.theme(), window, cx)
                .aria_label("Search actions"),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .meta_text()
                .text_color(host.theme().muted_foreground)
                .child(selected.map_or("Select an action.", |i| ACTIONS[i])),
        )
        .into_any_element()
}
