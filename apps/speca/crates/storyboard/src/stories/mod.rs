mod accordion;
mod agentic_chat;
mod alert;
mod alert_dialog;
mod aspect_ratio;
mod attachment;
mod avatar;
mod badge;
mod breadcrumb;
mod bubble;
mod button;
mod button_group;
mod calendar;
mod card;
mod carousel;
mod chart;
mod code_block;
mod collapsible;
mod combobox;
mod command;
mod context_menu;
mod dialog;
mod direction;
mod drawer;
mod dropdown_menu;
mod empty;
mod entity_view;
mod field;
mod foundations;
mod hover_card;
mod input;
mod input_group;
mod input_otp;
mod item;
mod kbd;
mod label;
mod left_sidebar;
mod marker;
mod menubar;
mod message;
mod message_scroller;
mod native_select;
mod navigation_menu;
mod pagination;
mod popover;
mod progress;
mod prompt;
mod questionnaire;
mod radio_group;
mod resizable;
mod right_sidebar;
mod scroll_area;
mod select;
mod selection;
mod separator;
mod sheet;
mod skeleton;
mod slider;
mod spinner;
mod table;
mod tabs;
mod textarea;
mod toast;
mod toggle;
mod toggle_group;
mod tooltip;
mod trace;
mod window_layout;
mod workspace_screen;

use crate::catalog::{Section, Story};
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
        Section::Components,
        "Colors",
        Icon::Colors,
        "Select a swatch to copy its hex value.",
        foundations::colors,
    )
    .group("Foundations"),
    Story::page(
        Section::Components,
        "Typography",
        Icon::Type,
        "Text styles for headings, interface labels and reading.",
        foundations::typography,
    )
    .group("Foundations"),
    accordion::STORY,
    alert::STORY,
    alert_dialog::STORY,
    aspect_ratio::STORY,
    avatar::STORY,
    badge::STORY,
    breadcrumb::STORY,
    button::STORY,
    button_group::STORY,
    calendar::STORY,
    card::STORY,
    carousel::STORY,
    chart::STORY,
    selection::CHECKBOX,
    collapsible::STORY,
    combobox::STORY,
    command::STORY,
    context_menu::STORY,
    dialog::STORY,
    direction::STORY,
    drawer::STORY,
    dropdown_menu::STORY,
    empty::STORY,
    field::STORY,
    hover_card::STORY,
    input::STORY,
    input_group::STORY,
    input_otp::STORY,
    item::STORY,
    kbd::STORY,
    label::STORY,
    menubar::STORY,
    native_select::STORY,
    navigation_menu::STORY,
    pagination::STORY,
    popover::STORY,
    progress::STORY,
    radio_group::STORY,
    resizable::STORY,
    scroll_area::STORY,
    select::STORY,
    separator::STORY,
    sheet::STORY,
    skeleton::STORY,
    slider::STORY,
    spinner::STORY,
    selection::SWITCH,
    table::STORY,
    tabs::STORY,
    textarea::STORY,
    toast::STORY,
    toggle::STORY,
    toggle_group::STORY,
    tooltip::STORY,
    attachment::STORY.group("AI components"),
    bubble::STORY.group("AI components"),
    code_block::STORY.group("AI components"),
    marker::STORY.group("AI components"),
    message::STORY.group("AI components"),
    message_scroller::STORY.group("AI components"),
    prompt::STORY.group("AI components"),
    questionnaire::STORY.group("AI components"),
    trace::STORY.group("AI components"),
    agentic_chat::STORY,
    window_layout::STORY,
    entity_view::STORY,
    left_sidebar::WORKSPACE,
    left_sidebar::PLAN,
    left_sidebar::CHANGES,
    left_sidebar::VERSION_CONTROL,
    right_sidebar::STORY,
    workspace_screen::STORY,
];
