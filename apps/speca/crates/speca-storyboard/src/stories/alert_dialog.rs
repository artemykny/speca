use crate::{Story, previews::Host};
use components::{AlertDialog, Dialog, Icon};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Alert dialog",
    Icon::Warning,
    "Ask for confirmation before discarding a draft.",
    {
        title: text("Discard this draft?"),
        description: text("Your unsaved changes will be lost."),
        cancel: text("Keep draft"),
        confirm: text("Discard"),
        size: choice(&["Default", "Small"], 0),
        icon: false,
        disabled: false,
    },
    |host, window, cx| {
        let dialog = Dialog::new("discard", title)
            .inline()
            .description(description)
            .cancel(cancel)
            .confirm(confirm)
            .confirm_disabled(disabled);
        let mut alert = AlertDialog::new(dialog).small(size == 1);
        if icon {
            alert = alert.media(Icon::Warning);
        }
        alert.render(host.theme(), window, cx)
    },
)
.passive();
