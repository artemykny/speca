use crate::{Story, previews::Host};
use components::{Icon, RadioGroup};
use gpui::prelude::*;
use storyboard::{component, mock};

pub(super) const STATUSES: [&str; 3] = ["Draft", "In review", "Approved"];

pub(super) const STORY: Story = component!(
    "Radio group",
    Icon::CheckCircle,
    "Choose one status with a click or an arrow key.",
    { status: choice(&STATUSES, 0), disabled: false, invalid: false },
    |host, _, cx| {
        RadioGroup::new("status", STATUSES, status)
            .disabled(disabled)
            .invalid(invalid)
            .on_select(mock!(cx, on_select => select(status)))
            .render(host.theme())
            .aria_label("Change status")
    },
);
