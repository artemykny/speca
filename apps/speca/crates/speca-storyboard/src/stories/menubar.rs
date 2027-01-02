use crate::Story;
use crate::previews::menubar;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Menubar",
    Icon::More,
    "A horizontal menu bar and its action list.",
    menubar::render,
)
.controls(&[Control::Toggle("Pin open", true)]);

#[cfg(all(test, debug_assertions))]
mod tests;
