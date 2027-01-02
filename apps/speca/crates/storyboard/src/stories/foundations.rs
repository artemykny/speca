use crate::catalog::Story;
use components::Icon;
use fixtures::previews::foundations;

pub(super) const COLORS: Story = Story::foundation(
    "Colors",
    Icon::Colors,
    "Select a swatch to copy its hex value.",
    foundations::colors,
);

pub(super) const TYPOGRAPHY: Story = Story::foundation(
    "Typography",
    Icon::Type,
    "Text styles for headings, interface labels and reading.",
    foundations::typography,
);

pub(super) const ICONS: Story = Story::foundation(
    "Icons",
    Icon::Grid,
    "The symbols used in controls and navigation.",
    foundations::icons,
);
