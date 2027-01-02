use crate::{Story, previews::Host};
use components::{Command, Icon, SelectOption};
use gpui::{prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Command",
    Icon::Keyboard,
    "A searchable list of commands grouped by context.",
    { placeholder: text("Search actions…"), empty: false },
    "Default" => |host, window, cx| {
        let actions = if empty { &[] } else { &ACTIONS[..] };
        let id = ("actions", host.state::<()>(cx).entity_id());
        let items = actions
            .iter()
            .map(|&label| SelectOption::new(label).group("Workspace"));
        Command::new(id, items)
            .placeholder(placeholder)
            .empty("No actions found.")
            .on_select(cx.listener(|host, index: &usize, _, cx| {
                host.log(ACTIONS[*index]);
                cx.notify();
            }))
            .render(host.theme(), window, cx)
            .aria_label("Search actions")
            .w(px(384.))
            .max_w_full()
    },
    "Empty" => props(empty: true),
);

const ACTIONS: [&str; 3] = ["Create change", "Open review", "View settings"];
