use crate::catalog::Story;
use components::Icon;
use fixtures::previews::field;

pub(super) const STORY: Story = Story::component(
    "Field",
    Icon::Pencil,
    "Validate a change name and show the result below the field.",
    field::render,
);

#[cfg(test)]
mod tests;
