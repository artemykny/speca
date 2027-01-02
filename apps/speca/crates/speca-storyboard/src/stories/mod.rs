mod agentic_chat;
mod entity_search;
mod entity_types;
mod entity_view;
mod foundations;
mod left_sidebar;
mod review;
mod right_sidebar;
mod selection;
mod source;
mod window_layout;
mod workspace;
mod workspace_setup;

use crate::Story;

pub static DEFAULT: &Story = &button::STORY;

// A component module exports STORY. Modules with several stories are
// declared above and register their constants by name.
macro_rules! catalog {
    (@module $module:ident) => { mod $module; };
    (@module $module:ident::$story:ident) => {};
    (@story $module:ident) => { $module::STORY };
    (@story $module:ident::$story:ident) => { $module::$story };
    (
        foundations { $($foundation:expr,)* }
        $($group:literal {
            $($module:ident $(::$story:ident)? $(=> [$($child:ident),+])?,)*
        })+
        stories { $($other:expr,)* }
    ) => {
        $($(catalog!(@module $module $(::$story)?);)*)+
        pub static STORIES: &[Story] = &[
            $($foundation,)*
            $($(
                catalog!(@story $module $(::$story)?)
                    .group($group)
                    $(.uses(&[$($child::STORY.name),+]))?,
            )*)+
            $($other,)*
        ];
    };
}

// List direct children after =>. Sample content passed to a generic slot
// (such as the document in Window layout) doesn't imply ownership.
catalog! {
    foundations {
        foundations::COLORS,
        foundations::TYPOGRAPHY,
        foundations::ICONS,
    }
    "Components" {
        accordion,
        alert,
        alert_dialog => [dialog],
        aspect_ratio,
        avatar,
        badge,
        breadcrumb,
        button,
        button_group => [button],
        calendar => [button],
        card,
        carousel => [button],
        chart,
        selection::CHECKBOX,
        collapsible => [button],
        combobox => [input_group],
        command => [input_group],
        context_menu => [dropdown_menu],
        dialog => [button],
        direction,
        drawer => [dialog],
        dropdown_menu => [popover],
        empty,
        field => [label],
        hover_card => [popover],
        input,
        input_group => [input, textarea],
        input_otp => [input],
        item,
        kbd,
        label,
        menubar => [dropdown_menu],
        native_select,
        navigation_menu => [dropdown_menu],
        pagination => [button],
        popover,
        progress,
        radio_group,
        resizable,
        scroll_area,
        select,
        separator,
        sheet => [dialog],
        skeleton,
        slider,
        spinner,
        selection::SWITCH,
        table,
        tabs => [button],
        textarea,
        toast => [button, spinner],
        toggle,
        toggle_group => [toggle],
        tooltip => [popover],
        tree => [button, context_menu],
    }
    "AI components" {
        attachment => [button],
        bubble,
        code_block => [button],
        marker,
        message => [bubble],
        message_scroller => [button, scroll_area],
        prompt => [button, input_group, popover, select, slider, tooltip],
        questionnaire => [button, input, kbd],
        trace => [spinner],
    }
    stories {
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
        review::SCENARIO.group("Review and refresh"),
        review::CONFLICT.group("Review and refresh"),
        review::PROPAGATE.group("Review and refresh"),
        entity_view::SCENARIO.group("Editing"),
        right_sidebar::SCENARIO.group("Editing"),
        left_sidebar::ACTIVATE.group("Version control"),
        left_sidebar::COMMIT_SCENARIO.group("Version control"),
        left_sidebar::MERGE_SCENARIO.group("Version control"),
        workspace_setup::SCENARIO.group("Workspace tools"),
        entity_types::SCENARIO.group("Workspace tools"),
        agentic_chat::SCENARIO.group("Workspace tools"),
    }
}
