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

use crate::Story;

pub static DEFAULT: &Story = &button::STORY;

// Record direct composition, including shared children. Sample content passed to
// a generic slot (such as the document in Window layout) doesn't imply ownership.
pub static STORIES: &[Story] = &[
    foundations::COLORS,
    foundations::TYPOGRAPHY,
    foundations::ICONS,
    accordion::STORY,
    alert::STORY,
    alert_dialog::STORY.uses(&[dialog::STORY.name]),
    aspect_ratio::STORY,
    avatar::STORY,
    badge::STORY,
    breadcrumb::STORY,
    button::STORY,
    button_group::STORY.uses(&[button::STORY.name]),
    calendar::STORY.uses(&[button::STORY.name]),
    card::STORY,
    carousel::STORY.uses(&[button::STORY.name]),
    chart::STORY,
    selection::CHECKBOX,
    collapsible::STORY.uses(&[button::STORY.name]),
    combobox::STORY.uses(&[input_group::STORY.name]),
    command::STORY.uses(&[input_group::STORY.name]),
    context_menu::STORY.uses(&[dropdown_menu::STORY.name]),
    dialog::STORY.uses(&[button::STORY.name]),
    direction::STORY,
    drawer::STORY.uses(&[dialog::STORY.name]),
    dropdown_menu::STORY.uses(&[popover::STORY.name]),
    empty::STORY,
    field::STORY.uses(&[label::STORY.name]),
    hover_card::STORY.uses(&[popover::STORY.name]),
    input::STORY,
    input_group::STORY.uses(&[input::STORY.name, textarea::STORY.name]),
    input_otp::STORY.uses(&[input::STORY.name]),
    item::STORY,
    kbd::STORY,
    label::STORY,
    menubar::STORY.uses(&[dropdown_menu::STORY.name]),
    native_select::STORY,
    navigation_menu::STORY.uses(&[dropdown_menu::STORY.name]),
    pagination::STORY.uses(&[button::STORY.name]),
    popover::STORY,
    progress::STORY,
    radio_group::STORY,
    resizable::STORY,
    scroll_area::STORY,
    select::STORY,
    separator::STORY,
    sheet::STORY.uses(&[dialog::STORY.name]),
    skeleton::STORY,
    slider::STORY,
    spinner::STORY,
    selection::SWITCH,
    table::STORY,
    tabs::STORY.uses(&[button::STORY.name]),
    textarea::STORY,
    toast::STORY.uses(&[button::STORY.name, spinner::STORY.name]),
    toggle::STORY,
    toggle_group::STORY.uses(&[toggle::STORY.name]),
    tooltip::STORY.uses(&[popover::STORY.name]),
    tree::STORY.uses(&[button::STORY.name, context_menu::STORY.name]),
    attachment::STORY
        .group("AI components")
        .uses(&[button::STORY.name]),
    bubble::STORY.group("AI components"),
    code_block::STORY
        .group("AI components")
        .uses(&[button::STORY.name]),
    marker::STORY.group("AI components"),
    message::STORY
        .group("AI components")
        .uses(&[bubble::STORY.name]),
    message_scroller::STORY
        .group("AI components")
        .uses(&[button::STORY.name, scroll_area::STORY.name]),
    prompt::STORY.group("AI components").uses(&[
        button::STORY.name,
        input_group::STORY.name,
        popover::STORY.name,
        select::STORY.name,
        slider::STORY.name,
        tooltip::STORY.name,
    ]),
    questionnaire::STORY.group("AI components").uses(&[
        button::STORY.name,
        input::STORY.name,
        kbd::STORY.name,
    ]),
    trace::STORY
        .group("AI components")
        .uses(&[spinner::STORY.name]),
    window_layout::STORY.uses(&[
        window_layout::ACTIVITY_BAR.name,
        window_layout::TAB_BAR.name,
    ]),
    window_layout::ACTIVITY_BAR,
    window_layout::TAB_BAR,
    entity_view::STORY.uses(&[
        entity_view::HEADER.name,
        entity_view::BRIEF.name,
        entity_view::FIELD_GROUP.name,
        entity_view::CHILDREN.name,
    ]),
    entity_view::HEADER.uses(&[review::COMMENTS.name]),
    entity_view::BRIEF.uses(&[entity_view::FIELD_GROUP.name]),
    entity_view::FIELD_GROUP.uses(&[entity_view::FIELD_EDITOR.name, label::STORY.name]),
    entity_view::FIELD_EDITOR.uses(&[
        input::STORY.name,
        select::STORY.name,
        selection::CHECKBOX.name,
        textarea::STORY.name,
    ]),
    entity_view::CHILDREN,
    entity_view::CHILD_DIALOG,
    source::STORY.uses(&[scroll_area::STORY.name]),
    source::OUTLINE.uses(&[source::STORY.name]),
    left_sidebar::WORKSPACE.uses(&[left_sidebar::ACTIVE_BRANCHES.name, left_sidebar::FILES.name]),
    left_sidebar::ACTIVE_BRANCHES,
    left_sidebar::FILES,
    entity_search::STORY,
    entity_search::DIALOG,
    left_sidebar::CHANGES,
    left_sidebar::COMMIT.uses(&[left_sidebar::COMMIT_FILES.name]),
    left_sidebar::COMMIT_FILES,
    left_sidebar::BRANCHES.uses(&[
        left_sidebar::HISTORY.name,
        left_sidebar::NEW_BRANCH.name,
        left_sidebar::MERGE.name,
        left_sidebar::BRANCH_ERROR.name,
        context_menu::STORY.name,
    ]),
    left_sidebar::HISTORY,
    left_sidebar::NEW_BRANCH,
    left_sidebar::MERGE,
    left_sidebar::BRANCH_ERROR,
    right_sidebar::STORY.uses(&[context_menu::STORY.name, tooltip::STORY.name]),
    review::PROPAGATION.uses(&[review::CHANGE_ROW.name]),
    review::CHANGE_ROW.uses(&[
        review::EDITS.name,
        review::SOURCE.name,
        review::COMMENTS.name,
    ]),
    review::REVIEW.uses(&[review::HEADER.name, review::EDITS.name, review::SOURCE.name]),
    review::HEADER.uses(&[review::COMMENTS.name]),
    review::EDITS,
    review::SOURCE,
    review::COMMENTS,
    entity_types::DEFINITION.uses(&[entity_types::MEMBERS.name]),
    entity_types::MEMBERS,
    entity_types::PACKAGES,
    entity_types::SOURCE,
    entity_types::UPDATE,
    agentic_chat::STORY.uses(&[agentic_chat::CONVERSATION.name, agentic_chat::PROMPT.name]),
    agentic_chat::CONVERSATION,
    agentic_chat::PROMPT,
    agentic_chat::MINIMIZED,
    workspace_setup::FOLDER_REVIEW,
    workspace_setup::ROOT_TYPE_PICKER.uses(&[workspace_setup::MARKETPLACE_TREE.name]),
    workspace_setup::MARKETPLACE_TREE,
    workspace_setup::ROOT_TYPE_DETAILS,
    workspace_setup::MARKETPLACE_CONNECTION,
    workspace::ENTITY,
    workspace::CHANGES,
    workspace::REVIEW,
    workspace_setup::STORY,
    review::SCENARIO,
    workspace_setup::SCENARIO,
    entity_view::SCENARIO,
    agentic_chat::SCENARIO,
    left_sidebar::SCENARIO,
    entity_types::SCENARIO,
];
