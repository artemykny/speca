use crate::{Story, previews::prompt};
use components::Icon;
use storyboard::Control;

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
    Control::Choice("Model", &prompt::MODELS, 0),
    Control::Choice("Reasoning effort", &prompt::EFFORTS, 1),
    Control::Toggle("Running", false),
    Control::Toggle("Disabled", false),
]);

#[cfg(all(test, debug_assertions))]
mod tests;
