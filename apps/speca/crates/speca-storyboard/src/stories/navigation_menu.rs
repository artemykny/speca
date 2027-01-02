use crate::Story;
use crate::previews::navigation_menu;
use components::Icon;
use storyboard::Control;

pub(super) const STORY: Story = Story::component(
    "Navigation menu",
    Icon::Tabs,
    "Inline links and a menu of related destinations.",
    navigation_menu::render,
)
.controls(&[Control::Toggle("Pin open", true)]);

#[cfg(all(test, debug_assertions))]
mod tests;
