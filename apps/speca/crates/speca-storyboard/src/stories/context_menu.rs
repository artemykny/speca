use crate::Story;
use crate::previews::context_menu;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Context menu",
    Icon::Button,
    "A contextual action list with disabled or destructive items.",
    context_menu::render,
)
.controls(&[
    Control::Toggle("Pin open", true),
    Control::Toggle("Allow delete", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
