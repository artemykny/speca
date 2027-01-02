use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::questionnaire;

pub(super) const STORY: Story = Story::component(
    "Questionnaire",
    Icon::Checkbox,
    "Single choice, multiple choice and text answers with optional keyboard shortcuts.",
    questionnaire::render,
)
.controls(&[Control::Choice(
    "Shortcuts",
    &["None", "Letters", "Numbers"],
    0,
)])
.cases(&["Single choice", "Multiple choice", "Text", "Error"]);

#[cfg(test)]
mod tests;
