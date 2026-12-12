mod badge;
mod button;
mod foundations;
mod selection;
mod tabs;
mod workspace;

use crate::catalog::Story;
use components::Icon;

const VARIANT_NAMES: &[&str] = &[
    "Default",
    "Secondary",
    "Outline",
    "Ghost",
    "Destructive",
    "Link",
];

pub static DEFAULT: &Story = &button::STORY;

pub static STORIES: &[Story] = &[
    Story::page(
        "Foundations",
        "Colors",
        Icon::Colors,
        "Select a swatch to copy its hex value.",
        foundations::colors,
    ),
    Story::page(
        "Foundations",
        "Typography",
        Icon::Type,
        "Text styles for headings, interface labels and reading.",
        foundations::typography,
    ),
    button::STORY,
    badge::STORY,
    selection::CHECKBOX,
    selection::SWITCH,
    tabs::STORY,
    Story::page(
        "Screens",
        "Workspace",
        Icon::PanelLeft,
        "Browse Shiftbook entities and follow their dependencies.",
        workspace::render,
    )
    .cases(&["Browsing", "Empty workspace"]),
];
