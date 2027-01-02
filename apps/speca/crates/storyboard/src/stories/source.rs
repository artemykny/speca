use crate::catalog::Story;
use components::Icon;
use fixtures::previews::source;

pub(super) const STORY: Story = Story::view(
    "Source listing",
    Icon::Code,
    "Line numbers, fold markers and syntax highlighting in a source file.",
    source::listing,
)
.group("Entity")
.cases(&["Expanded", "Folded"]);

pub(super) const OUTLINE: Story = Story::view(
    "Package outline",
    Icon::Box,
    "Declarations grouped by file, with an expanded source excerpt.",
    source::outline,
)
.group("Entity")
.composable();

#[cfg(all(test, debug_assertions))]
mod tests;
