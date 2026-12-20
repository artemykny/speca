use crate::catalog::{Control, Story};
use components::Icon;
use fixtures::previews::questionnaire;

pub(super) const STORY: Story = Story::component(
    "Questionnaire",
    Icon::Checkbox,
    "Collect a status and change name in two steps.",
    questionnaire::render,
)
.controls(&[Control::Choice(
    "Shortcuts",
    &["None", "Letters", "Numbers"],
    0,
)])
.cases(&["Required", "Multiple choice"]);

#[cfg(test)]
mod tests;
