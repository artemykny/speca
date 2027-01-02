use super::input;
use crate::catalog::Story;
use components::Icon;
use fixtures::previews::input_otp;

pub(super) const STORY: Story = Story::component(
    "Input OTP",
    Icon::Keyboard,
    "Six digit slots for a verification code.",
    input_otp::render,
)
.cases(&["Empty", "Filled"])
.controls(input::STATES);

#[cfg(test)]
mod tests;
