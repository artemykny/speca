use crate::catalog::Story;
use components::Icon;
use fixtures::previews::menubar;

pub(super) const STORY: Story = Story::component(
    "Menubar",
    Icon::More,
    "Use the arrow keys to move between menus and actions.",
    menubar::render,
);

#[cfg(all(test, debug_assertions))]
mod tests;
