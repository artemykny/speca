use super::{WorkspaceScreen, actions, branches, heading, history::history, stack};
use crate::models::branches::Branch;
use components::{
    Button, Dialog, DialogAction, Field, Icon, Input, Label, Select, Tooltip, TreeItem, UiText,
};
use gpui::{AnyElement, Context, Div, Pixels, Role, Window, div, prelude::*, px};

#[derive(Clone, Default)]
pub(in crate::views::left_sidebar) struct Draft {
    name: String,
    source: usize,
}

fn set_draft(g: &mut WorkspaceScreen, value: Option<Draft>, cx: &mut Context<WorkspaceScreen>) {
    g.sidebar.draft = value;
    cx.notify();
}

fn create(g: &mut WorkspaceScreen, draft: &Draft, cx: &mut Context<WorkspaceScreen>) {
    let name = draft.name.trim();
    let repository = g
        .session_for(draft.source)
        .sidebar
        .repository
        .read(cx)
        .fork();
    let index = g.sidebar.branches.update(cx, |branches, _| {
        branches.add(Branch::new(name.to_owned(), true))
    });
    g.add_branch(index, cx);
    g.session_for(index)
        .sidebar
        .repository
        .update(cx, |repo, _| *repo = repository);
    g.set_expanded("History", true);
    branches::switch(g, index, cx);
}

fn new_branch_dialog(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let t = g.theme;
    let draft = g.sidebar.draft.clone()?;
    let list = &g.sidebar.branches;
    let name = draft.name.trim();
    let error = list.read(cx).validate(name).err();
    let visible_error = error.filter(|_| !name.is_empty());
    let focus = window
        .use_keyed_state("branch-name-focus", cx, |_, cx| {
            cx.focus_handle().tab_index(0).tab_stop(true)
        })
        .read(cx)
        .clone();
    let source = draft.source;
    let input = Input::new("branch-name", draft.name.clone())
        .focus_handle(&focus)
        .placeholder("Branch name")
        .invalid(visible_error.is_some())
        .on_change(cx.listener(move |g, name: &String, _, cx| {
            set_draft(
                g,
                Some(Draft {
                    name: name.clone(),
                    source,
                }),
                cx,
            );
        }))
        .render(t, window, cx)
        .aria_label("Branch name")
        .debug_selector(|| "branch-name".into());
    let name_field = Field::new(
        "name-field",
        Label::new("Branch name").for_control(&focus),
        input,
    )
    .error(visible_error.unwrap_or_default())
    .render(t)
    .when(visible_error.is_some(), |s| {
        s.debug_selector(|| "branch-error".into())
    });
    let name = draft.name.clone();
    let source_focus = window
        .use_keyed_state("branch-source-focus", cx, |_, cx| {
            cx.focus_handle().tab_index(0).tab_stop(true)
        })
        .read(cx)
        .clone();
    let local = &list.read(cx).local;
    let ids = local.keys().copied().collect::<Vec<_>>();
    let select = Select::new("branch-source", local.values().map(|b| b.name.clone()))
        .selected(ids.iter().position(|&id| id == source).unwrap())
        .focus_handle(&source_focus)
        .on_select(cx.listener(move |g, source: &usize, _, cx| {
            set_draft(
                g,
                Some(Draft {
                    name: name.clone(),
                    source: ids[*source],
                }),
                cx,
            );
        }))
        .render(t, window, cx)
        .w_full()
        .aria_label("Start from")
        .debug_selector(|| "branch-source".into());
    let base = &g.session_for(source).sidebar.repository;
    let source_field = Field::new(
        "source-field",
        Label::new("Start from").for_control(&source_focus),
        select,
    );
    let source_field = if let Some(tip) = base.read(cx).history.last() {
        source_field.description(match tip.short_id {
            Some(hash) => format!("{hash} · {}", tip.subject),
            None => tip.subject.clone(),
        })
    } else {
        source_field
    };
    Some(
        Dialog::new("new-branch-dialog", "New branch")
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(name_field)
                    .child(source_field.render(t)),
            )
            .cancel("Cancel")
            .confirm("Create and switch")
            .confirm_disabled(error.is_some())
            .confirm_on_enter(&focus)
            .on_action(cx.listener(move |g, action, _, cx| {
                if *action == DialogAction::Confirm {
                    create(g, &draft, cx);
                }
                set_draft(g, None, cx);
            }))
            .render(t, window, cx),
    )
}

pub(in crate::views::left_sidebar) fn branch_panel(
    g: &WorkspaceScreen,
    width: Pixels,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let list = &g.sidebar.branches;
    let selected = g.sidebar.inspecting.unwrap_or(g.branch);
    let plus = Button::icon_action(
        "new-branch",
        "New branch",
        Icon::Plus.render(15., t.muted_foreground),
    )
    .hover_bg(t.border)
    .on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        g.set_expanded("Local branches", true);
        set_draft(
            g,
            Some(Draft {
                source: selected,
                ..Draft::default()
            }),
            cx,
        );
    }))
    .render(t)
    .debug_selector(|| "new-branch".into())
    .size(px(22.))
    .rounded(px(4.));
    let plus = Tooltip::new("new-branch", plus, "New branch").render(t, window, cx);
    let expanded = g.expanded("Local branches", true);
    let header = heading(
        "Local branches",
        expanded,
        move |g, cx| {
            g.set_expanded("Local branches", !expanded);
            cx.notify();
        },
        t,
        cx,
    )
    .when(width < px(165.), |s| s.text_size(px(12.)))
    .debug_selector(|| "group-Local branches".into())
    .child(plus.ml_auto());
    let mut local = div().flex().flex_col().child(header);
    if expanded {
        let mut rows = div().flex().flex_col().py_1();
        let mut local_branches = list
            .read(cx)
            .local
            .iter()
            .map(|(&id, branch)| (id, branch.clone()))
            .collect::<Vec<_>>();
        local_branches.sort_by_key(|(_, item)| !item.active);
        for (index, item) in local_branches {
            let current = index == g.branch;
            let status = if item.active { "Active" } else { "Inactive" };
            let narrow = width < px(210.);
            let mut item_row = TreeItem::new(format!("local-{}", item.name), item.name.clone(), 0)
                .selected(index == selected)
                .icon(
                    Icon::Branch,
                    if current {
                        t.blue()
                    } else {
                        t.muted_foreground
                    },
                )
                .on_activate(cx.listener(move |g, _, _, cx| {
                    branches::switch(g, index, cx);
                }));
            if !narrow {
                item_row = item_row.detail(status);
            }
            let row = item_row
                .render_row(t)
                .w_full()
                .aria_level(2)
                .aria_description(status)
                .when(narrow, |s| {
                    s.child(
                        div()
                            .ml_auto()
                            .mr(px(4.))
                            .size(px(7.))
                            .flex_none()
                            .rounded_full()
                            .when_else(
                                item.active,
                                |dot| dot.bg(t.chart[2]),
                                |dot| dot.border_1().border_color(t.muted_foreground),
                            ),
                    )
                });
            let title = format!("{} · {status}", item.name);
            let menu = actions::menu(g, index, row, window, cx);
            rows = rows.child(
                Tooltip::new(("local-branch", index), menu, title)
                    .for_child()
                    .render(t, window, cx),
            );
        }
        local = local.child(rows);
    }
    let sections = stack()
        .id("branches-tree")
        .role(Role::Tree)
        .aria_label("Branches")
        .gap(px(6.))
        .child(local)
        .child(history(g, selected, width, window, cx));
    div()
        .size_full()
        .child(
            div()
                .id("branch-scroll")
                .size_full()
                .compact_text()
                .overflow_y_scroll()
                .py(px(5.))
                .child(sections),
        )
        .children(new_branch_dialog(g, window, cx))
        .children(actions::dialog(g, window, cx))
}
