use super::input;
use crate::Story;
use crate::previews::input_otp;
use components::Icon;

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
