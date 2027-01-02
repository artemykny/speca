use crate::Story;
use crate::previews::field;
use components::Icon;

pub(super) const STORY: Story = Story::component(
    "Field",
    Icon::Pencil,
    "A labeled input with help text and an optional validation message.",
    field::render,
)
.cases(&["Default", "Error"]);

#[cfg(all(test, debug_assertions))]
mod tests;
