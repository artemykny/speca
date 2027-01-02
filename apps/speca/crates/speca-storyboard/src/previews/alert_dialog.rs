use super::Host;
use components::{AlertDialog, Dialog, Icon};
use gpui::{AnyElement, Context, Window};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let dialog = Dialog::new("discard", "Discard this draft?")
        .inline()
        .description("Your unsaved changes will be lost.")
        .cancel("Keep draft")
        .confirm("Discard")
        .confirm_disabled(host.enabled("Disabled"));
    let mut alert = AlertDialog::new(dialog).small(host.enabled("Size"));
    if host.enabled("Icon") {
        alert = alert.media(Icon::Warning);
    }
    alert.render(host.theme(), window, cx)
}
