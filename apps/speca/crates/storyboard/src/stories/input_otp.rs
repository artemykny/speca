use super::input;
use crate::catalog::Story;
use components::Icon;
use fixtures::previews::input_otp;

pub(super) const STORY: Story = Story::component(
    "Input OTP",
    Icon::Keyboard,
    "Type or paste a six-digit verification code.",
    input_otp::render,
)
.controls(input::STATES);

#[cfg(test)]
mod tests;
