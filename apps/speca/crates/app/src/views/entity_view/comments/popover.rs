use super::{
    Name, Phase, Target, WorkspaceScreen, available, begin, excerpt, finish, meta, picking,
    popup_placement, remove, stack,
};
use crate::models::inspector::refresh::Comment;
use components::{
    Button, ButtonSize, ButtonVariant, Icon, OverlayAlign, OverlaySide, Placement, Popover, Theme,
    Tooltip, UiText,
};
use gpui::{
    Context, Div, FontWeight, Role, Stateful, Window, container_query, deferred, div, prelude::*,
    px,
};
use std::{cell::Cell, rc::Rc};

const PANEL_WIDTH: f32 = 344.;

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
    let label = g.sidebar.catalog.label(name);
    let editing = state.read(cx).draft.is_some();
    let (button, description) = control(name, &label, count, editing, t);
    let tooltip = if let Some(refresh) = refresh.filter(|_| count > 0 && !editing) {
        let title = format!("Comments · {label}");
        let entries = refresh.feedback.iter().map(|entry| {
            (
                entry.id,
                &entry.comment,
                refresh.phase == Phase::Running && entry.sent_as.is_none(),
            )
        });
        let content = panel(title.clone(), entries, t, window, |button, action| {
            button.on_click(cx.listener(move |g, _, window, cx| match action {
                Action::Add => begin(g, name, Target::New(None), window, cx),
                Action::Edit(id) => begin(g, name, Target::Edit(id), window, cx),
                Action::Remove(id) => remove(g, name, id, cx),
            }))
        });
        let location = state.read(cx);
        let (width, offset) = popup_placement(location.bounds, location.button, PANEL_WIDTH);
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

pub(in super::super) fn trigger(name: Name, count: usize, t: Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .child(control(name, name, count, false, t).0)
}

pub(in super::super) fn open_trigger(
    name: Name,
    notes: &[Comment],
    t: Theme,
    window: &Window,
) -> Div {
    let button = control(name, name, notes.len(), false, t)
        .0
        .aria_expanded(true)
        .bg(t.muted);
    let panel = list(name, notes, t, window);
    // Measure the counter before placing the detached list, including on the first frame.
    let bounds = Rc::new(Cell::default());
    let target = bounds.clone();
    let counter = div()
        .flex()
        .child(button)
        .on_children_prepainted(move |children, _, _| {
            target.set(children[0]);
        });
    let overlay = container_query(move |size, window, _| {
        let (width, offset) =
            popup_placement(window.content_mask().bounds, bounds.get(), PANEL_WIDTH);
        div().relative().size_full().child(deferred(
            panel
                .absolute()
                .left(offset)
                .top(size.height + px(4.))
                .w(width)
                .max_w(width),
        ))
    });
    div()
        .relative()
        .flex()
        .flex_none()
        .child(counter)
        .child(overlay.absolute().inset_0())
}

fn control(
    name: Name,
    label: &str,
    count: usize,
    editing: bool,
    t: Theme,
) -> (Stateful<Div>, String) {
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
    (button, description)
}

#[derive(Clone, Copy)]
enum Action {
    Add,
    Edit(usize),
    Remove(usize),
}

pub fn list(name: Name, comments: &[Comment], t: Theme, window: &Window) -> Div {
    let title = format!("Comments · {name}");
    let rows = comments
        .iter()
        .enumerate()
        .map(|(id, comment)| (id, comment, false));
    Popover::surface(t)
        .w(px(PANEL_WIDTH))
        .max_w_full()
        .child(panel(title, rows, t, window, |button, _| button))
}

fn panel<'a>(
    title: String,
    entries: impl IntoIterator<Item = (usize, &'a Comment, bool)>,
    t: Theme,
    window: &Window,
    bind: impl Fn(Stateful<Div>, Action) -> Stateful<Div>,
) -> Stateful<Div> {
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
                .child(title),
        )
        .child(bind(
            Button::icon_action(
                "new-comment",
                "Comment on entity",
                Icon::Plus.render(14., t.muted_foreground),
            )
            .size(ButtonSize::IconExtraSmall)
            .render(t)
            .debug_selector(|| "new-comment".into()),
            Action::Add,
        ));
    let content = stack()
        .id("comments-panel")
        .debug_selector(|| "comments-panel".into())
        .max_h(px(360.).min(window.viewport_size().height * 0.6))
        .p(px(8.))
        .child(header);
    let mut list = stack();
    for (i, (id, comment, pending)) in entries.into_iter().enumerate() {
        let edit = Button::icon_action(
            "edit",
            "Edit comment",
            Icon::Pencil.render(13., t.muted_foreground),
        )
        .size(ButtonSize::IconExtraSmall)
        .render(t)
        .debug_selector(move || format!("edit-comment-{i}"));
        let remove = Button::icon_action(
            "remove",
            "Remove comment",
            Icon::Close.render(13., t.muted_foreground),
        )
        .size(ButtonSize::IconExtraSmall)
        .render(t)
        .debug_selector(move || format!("remove-comment-{i}"));
        let actions = div()
            .flex()
            .flex_none()
            .child(bind(edit, Action::Edit(id)))
            .child(bind(remove, Action::Remove(id)));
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
            .when(pending, |s| s.child(meta("For the next refresh", t)));
        let head = div().flex().gap(px(4.)).items_start();
        let row = if let Some(selection) = &comment.selection {
            row.child(head.child(excerpt(selection, t).flex_1()).child(actions))
                .child(message)
        } else {
            row.child(head.child(message.flex_1().min_w_0()).child(actions))
        };
        list = list.child(row);
    }
    content.child(
        div()
            .id("comment-list")
            .min_h_0()
            .overflow_y_scroll()
            .child(list),
    )
}
