use super::Host;
use components::{Command, SelectOption};
use gpui::{AnyElement, Context, Window, prelude::*, px};

const ACTIONS: [&str; 3] = ["Create change", "Open review", "View settings"];

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let actions = if host.case() == 0 { &ACTIONS[..] } else { &[] };
    let id = ("actions", host.state::<()>(cx).entity_id());
    let items = actions
        .iter()
        .map(|&label| SelectOption::new(label).group("Workspace"));
    Command::new(id, items)
        .placeholder("Search actions…")
        .empty("No actions found.")
        .on_select(cx.listener(|host, index: &usize, _, cx| {
            host.log(ACTIONS[*index]);
            cx.notify();
        }))
        .render(host.theme(), window, cx)
        .aria_label("Search actions")
        .w(px(384.))
        .max_w_full()
        .into_any_element()
}
