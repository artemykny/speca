use super::{
    Name, Phase, Target, WorkspaceScreen, available, begin, excerpt, finish, meta, picking, remove,
    stack,
};
use crate::{entities::file_name, models::inspector::refresh::Refresh};
use components::{
    Button, ButtonSize, ButtonVariant, Icon, OverlayAlign, OverlaySide, Placement, Popover, Theme,
    Tooltip, UiText,
};
use gpui::{Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px};

pub(crate) fn button(
    g: &WorkspaceScreen,
    name: Name,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<Div> {
    if !available(g, name, cx) {
        return None;
    }
    let t = g.theme;
    let state = picking(g, name, cx);
    let refresh = g.session().inspector.read(cx).refreshes.get(name);
    let count = refresh.map_or(0, |r| r.feedback.len());
    let label = file_name(name);
    let editing = state.read(cx).draft.is_some();
    let description = match count {
        _ if editing => format!("Close comment editor for {label}"),
        0 => format!("Comment on {label}"),
        1 => format!("Show 1 comment for {label}"),
        n => format!("Show {n} comments for {label}"),
    };
    let (size, color) = if count == 0 {
        (ButtonSize::IconExtraSmall, t.muted_foreground)
    } else {
        (ButtonSize::ExtraSmall, t.blue())
    };
    let id = if editing {
        "close-comment-editor"
    } else {
        "show-comments"
    };
    let button = Button::new(id, count.to_string())
        .aria_label(description.clone())
        .variant(ButtonVariant::Ghost)
        .size(size)
        .popup_trigger()
        .icon(Icon::ChatCircle)
        .icon_color(color)
        .render(t)
        .debug_selector(move || format!("show-comments-{name}"));
    let tooltip = if let Some(refresh) = refresh.filter(|_| count > 0 && !editing) {
        let title = format!("Comments · {label}");
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .pl(px(6.))
            .pb(px(5.))
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(title.clone()),
            )
            .child(add_button(name, t, cx));
        let content = stack()
            .id("comments-panel")
            .debug_selector(|| "comments-panel".into())
            .max_h(px(360.).min(window.viewport_size().height * 0.6))
            .p(px(8.))
            .child(header)
            .child(list(name, refresh, t, cx));
        let (width, offset) = state.read(cx).popup_placement(344.);
        let popup = Popover::new("comments-popover", button, content)
            .compact(width, title)
            .placement(Placement {
                align: OverlayAlign::Start,
                align_offset: offset.into(),
                ..Placement::new(OverlaySide::Bottom)
            })
            .render(t, window, cx);
        Tooltip::new("comments-tip", popup, description).for_child()
    } else {
        // The editor replaces the list while adding or editing a comment.
        let button =
            button
                .aria_expanded(editing)
                .on_click(cx.listener(move |g, _, window, cx| {
                    if editing {
                        finish(g, name, false, window, cx);
                    } else {
                        begin(g, name, Target::New(None), window, cx);
                    }
                }));
        Tooltip::new("comment-editor-tip", button, description)
    };
    Some(
        div()
            .flex()
            .flex_none()
            .child(tooltip.render(t, window, cx))
            .on_children_prepainted(move |children, window, cx| {
                if let Some(&bounds) = children.first()
                    && state.read(cx).button != bounds
                {
                    state.update(cx, |s, _| s.button = bounds);
                    if editing {
                        window.on_next_frame(|window, _| window.refresh());
                    }
                }
            }),
    )
}

fn add_button(name: Name, t: Theme, cx: &Context<WorkspaceScreen>) -> Stateful<Div> {
    Button::icon_action(
        "new-comment",
        "Comment on entity",
        Icon::Plus.render(14., t.muted_foreground),
    )
    .size(ButtonSize::IconExtraSmall)
    .on_click(cx.listener(move |g, _, window, cx| begin(g, name, Target::New(None), window, cx)))
    .render(t)
    .debug_selector(|| "new-comment".into())
}

fn list(name: Name, refresh: &Refresh, t: Theme, cx: &Context<WorkspaceScreen>) -> Stateful<Div> {
    let running = refresh.phase == Phase::Running;
    let mut list = stack();
    for (i, entry) in refresh.feedback.iter().enumerate() {
        let id = entry.id;
        let comment = &entry.comment;
        let actions =
            div()
                .flex()
                .flex_none()
                .child(
                    Button::icon_action(
                        "edit",
                        "Edit comment",
                        Icon::Pencil.render(13., t.muted_foreground),
                    )
                    .size(ButtonSize::IconExtraSmall)
                    .on_click(cx.listener(move |g, _, window, cx| {
                        begin(g, name, Target::Edit(id), window, cx)
                    }))
                    .render(t)
                    .debug_selector(move || format!("edit-comment-{i}")),
                )
                .child(
                    Button::icon_action(
                        "remove",
                        "Remove comment",
                        Icon::Close.render(13., t.muted_foreground),
                    )
                    .size(ButtonSize::IconExtraSmall)
                    .on_click(cx.listener(move |g, _, _, cx| remove(g, name, id, cx)))
                    .render(t)
                    .debug_selector(move || format!("remove-comment-{i}")),
                );
        let message = div()
            .id("message")
            .role(Role::Label)
            .aria_label(comment.text.clone())
            .debug_selector(move || format!("refresh-comment-{i}"))
            .ui_text()
            .child(comment.text.clone());
        let row = stack()
            .id(("comment", id))
            .role(Role::Group)
            .gap(px(5.))
            .mx(px(6.))
            .py(px(8.))
            .when(i != 0, |s| s.border_t_1().border_color(t.border))
            .when(running && entry.sent_as.is_none(), |s| {
                s.child(meta("For the next refresh", t))
            });
        let head = div().flex().gap(px(4.)).items_start();
        let row = if let Some(selection) = &comment.selection {
            row.child(head.child(excerpt(selection, t).flex_1()).child(actions))
                .child(message)
        } else {
            row.child(head.child(message.flex_1().min_w_0()).child(actions))
        };
        list = list.child(row);
    }
    div()
        .id("comment-list")
        .min_h_0()
        .overflow_y_scroll()
        .child(list)
}
