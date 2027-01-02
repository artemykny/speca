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
mod entity_search;
mod entity_types;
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
mod review;
mod right_sidebar;
mod scroll_area;
mod select;
mod selection;
mod separator;
mod sheet;
mod skeleton;
mod slider;
mod source;
mod spinner;
mod table;
mod tabs;
mod textarea;
mod toast;
mod toggle;
mod toggle_group;
mod tooltip;
mod trace;
mod tree;
mod window_layout;
mod workspace;
mod workspace_setup;

use crate::catalog::Story;

pub static DEFAULT: &Story = &button::STORY;

pub static STORIES: &[Story] = &[
    foundations::COLORS,
    foundations::TYPOGRAPHY,
    foundations::ICONS,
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
    tree::STORY,
    attachment::STORY.group("AI components"),
    bubble::STORY.group("AI components"),
    code_block::STORY.group("AI components"),
    marker::STORY.group("AI components"),
    message::STORY.group("AI components"),
    message_scroller::STORY.group("AI components"),
    prompt::STORY.group("AI components"),
    questionnaire::STORY.group("AI components"),
    trace::STORY.group("AI components"),
    window_layout::STORY,
    window_layout::ACTIVITY_BAR,
    window_layout::TAB_BAR,
    entity_view::STORY,
    entity_view::HEADER,
    entity_view::BRIEF,
    entity_view::FIELD_GROUP,
    entity_view::FIELD_EDITOR,
    entity_view::CHILDREN,
    entity_view::CHILD_DIALOG,
    source::STORY,
    source::OUTLINE,
    left_sidebar::WORKSPACE,
    left_sidebar::ACTIVE_BRANCHES,
    left_sidebar::FILES,
    entity_search::STORY,
    entity_search::DIALOG,
    left_sidebar::CHANGES,
    left_sidebar::COMMIT,
    left_sidebar::COMMIT_FILES,
    left_sidebar::BRANCHES,
    left_sidebar::HISTORY,
    left_sidebar::NEW_BRANCH,
    left_sidebar::MERGE,
    left_sidebar::BRANCH_ERROR,
    right_sidebar::STORY,
    review::PROPAGATION,
    review::CHANGE_ROW,
    review::REVIEW,
    review::HEADER,
    review::EDITS,
    review::SOURCE,
    review::COMMENTS,
    entity_types::DEFINITION,
    entity_types::MEMBERS,
    entity_types::PACKAGES,
    entity_types::SOURCE,
    entity_types::UPDATE,
    agentic_chat::STORY,
    agentic_chat::CONVERSATION,
    agentic_chat::PROMPT,
    agentic_chat::MINIMIZED,
    workspace_setup::FOLDER_REVIEW,
    workspace_setup::ROOT_TYPE_PICKER,
    workspace_setup::MARKETPLACE_TREE,
    workspace_setup::ROOT_TYPE_DETAILS,
    workspace_setup::MARKETPLACE_CONNECTION,
    workspace::ENTITY,
    workspace::CHANGES,
    workspace::REVIEW,
    workspace_setup::STORY,
];
