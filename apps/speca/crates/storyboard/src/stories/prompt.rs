use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::{EFFORTS, MODELS, previews::prompt};

pub(super) const STORY: Story = Story::component(
    "Prompt",
    Icon::ArrowUp,
    "Compose a message and choose a model and reasoning effort.",
    prompt::render,
)
.cases(&[
    "Default",
    "With attachment",
    "Reasoning effort",
    "Model list",
])
.controls(&[
    Control::Choice("Model", &MODELS, 0),
    Control::Choice("Reasoning effort", &EFFORTS, 1),
    Control::Toggle("Running", false),
    Control::Toggle("Disabled", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
