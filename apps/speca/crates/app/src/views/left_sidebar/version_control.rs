mod actions;
mod history;
mod local_branches;

pub(super) use actions::Pending;
pub(super) use local_branches::{Draft, branch_panel};

use std::collections::{HashMap, HashSet};

use super::{PANEL_INSET, WorkspaceScreen, branches, meta, stack};
use components::{
    Button, ButtonGroup, ButtonSize, DropdownMenu, DropdownMenuSize, Field, Icon, Input, InputSize,
    MenuItem, OverlayAlign, OverlaySide, Placement, Theme, Tooltip, TreeItem,
};
use gpui::{Context, Div, FontWeight, KeyDownEvent, Role, Stateful, Window, div, prelude::*, px};

#[derive(Default)]
pub(super) struct State {
    message: String,
    missing_message: bool,
    collapsed: HashSet<(bool, &'static str)>,
    // Each open commit owns the paths collapsed in its file tree.
    expanded_commits: HashMap<usize, HashSet<&'static str>>,
    selected: Option<Selection>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    File(&'static str),
    Commit(usize),
}

fn commit(g: &mut WorkspaceScreen, all: bool, cx: &mut Context<WorkspaceScreen>) {
    let sidebar = &mut g.session_mut().sidebar;
    let state = &mut sidebar.version_control;
    if let Some(id) = sidebar
        .repository
        .update(cx, |repo, _| repo.commit(&state.message, all))
    {
        state.message.clear();
        state.selected = Some(Selection::Commit(id));
        g.set_expanded("History", true);
        cx.notify();
    }
}

fn composer(g: &WorkspaceScreen, window: &mut Window, cx: &mut Context<WorkspaceScreen>) -> Div {
    let t = g.theme;
    let sidebar = &g.session().sidebar;
    let repo = sidebar.repository.read(cx);
    let enabled = repo.actions.is_some();
    let staged = enabled && repo.changes.iter().any(|file| file.staged);
    let message = sidebar.version_control.message.clone();
    let empty = message.trim().is_empty();
    let shortcut = if cfg!(target_os = "macos") {
        "⌘Enter"
    } else {
        "Ctrl+Enter"
    };
    let focus = window
        .use_keyed_state("commit-focus", cx, |_, cx| {
            cx.focus_handle().tab_index(0).tab_stop(true)
        })
        .read(cx)
        .clone();
    let invalid = sidebar.version_control.missing_message;
    let input = Input::new("commit-message", message)
        .size(InputSize::Small)
        .focus_handle(&focus)
        .placeholder(format!("Message ({shortcut})"))
        .invalid(invalid)
        .on_change(cx.listener(|g, text: &String, _, cx| {
            let state = &mut g.session_mut().sidebar.version_control;
            state.message.clone_from(text);
            state.missing_message = false;
            cx.notify();
        }))
        .render(t, window, cx)
        .capture_key_down(cx.listener(move |g, event: &KeyDownEvent, w, cx| {
            let key = &event.keystroke;
            let command = if cfg!(target_os = "macos") {
                key.modifiers.platform
            } else {
                key.modifiers.control
            };
            if command && key.key == "enter" {
                w.prevent_default();
                cx.stop_propagation();
                if staged && !event.is_held {
                    g.session_mut().sidebar.version_control.missing_message = empty;
                    commit(g, false, cx);
                    cx.notify();
                }
            }
        }))
        .debug_selector(|| "commit-message".into())
        .aria_label("Commit message")
        .aria_description(format!("{shortcut} commits staged changes"));
    let submit = Button::new("commit", "Commit")
        .size(ButtonSize::Small)
        .aria_label("Commit staged changes")
        .icon(Icon::CheckRegular)
        .disabled(!staged)
        .on_click(cx.listener(move |g, _, w, cx| {
            if empty {
                g.session_mut().sidebar.version_control.missing_message = true;
                focus.focus(w, cx);
                cx.notify();
            } else {
                commit(g, false, cx);
            }
        }));
    let trigger = Button::new("commit-options", "More commit actions")
        .size(ButtonSize::IconExtraSmall)
        .icon(Icon::ChevronDown)
        .popup_trigger();
    let actions = ButtonGroup::new("commit-actions")
        .button_with(submit, |button| {
            button.flex_1().debug_selector(|| "commit".into())
        })
        .button_with(trigger, |button| {
            let trigger = button
                .h(px(Theme::SMALL_CONTROL_HEIGHT))
                .debug_selector(|| "commit-options".into());
            DropdownMenu::new(
                "commit-menu",
                trigger,
                [
                    MenuItem::new(0, "Commit staged").disabled(!staged || empty),
                    MenuItem::new(1, "Commit all").disabled(!enabled || empty),
                ],
            )
            .size(DropdownMenuSize::Small)
            .placement(Placement {
                align: OverlayAlign::End,
                ..Placement::new(OverlaySide::Bottom)
            })
            .on_select(cx.listener(|g, command: &usize, _, cx| commit(g, *command == 1, cx)))
            .render(t, window, cx)
        })
        .render(t)
        .aria_label("Commit actions");
    stack()
        .p(px(5.))
        .gap_2()
        .child(input)
        .when(invalid, |s| {
            s.child(Field::error_message("Enter a commit message.", t))
        })
        .child(actions)
}

fn stage_button(
    g: &WorkspaceScreen,
    path: Option<&'static str>,
    staged: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> gpui::Stateful<Div> {
    let t = g.theme;
    let (verb, icon) = if staged {
        ("Unstage", Icon::Minus)
    } else {
        ("Stage", Icon::Plus)
    };
    let name = path.map_or("all", |path| path.rsplit('/').next().unwrap());
    let label = if path.is_some() {
        format!("{verb} changes")
    } else {
        format!("{verb} all changes")
    };
    let action = Button::icon_action(
        verb,
        format!("{verb} {name}"),
        icon.render(15., t.muted_foreground),
    )
    .hover_bg(t.border)
    .on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        let sidebar = &mut g.session_mut().sidebar;
        sidebar
            .repository
            .update(cx, |repo, _| repo.set_staged(path, !staged));
        // Reveal the destination without expanding unrelated folders.
        sidebar.version_control.collapsed.retain(|&(group, item)| {
            group == staged
                || path.is_some_and(|path| {
                    item != "Staged Changes" && item != "Changes" && !path.starts_with(item)
                })
        });
        sidebar.version_control.missing_message = false;
        cx.notify();
    }))
    .render(t)
    .debug_selector(move || format!("{}-{name}", verb.to_lowercase()))
    .size(px(22.))
    .rounded(px(4.))
    .when(path.is_some(), |s| {
        s.opacity(0.).group_hover("tree-item", |s| s.opacity(1.))
    })
    .focus_visible(|s| s.opacity(1.).bg(t.border));
    Tooltip::new((gpui::ElementId::from(verb), name), action, label).render(t, window, cx)
}

fn toggle(g: &mut WorkspaceScreen, key: (bool, &'static str), cx: &mut Context<WorkspaceScreen>) {
    let collapsed = &mut g.session_mut().sidebar.version_control.collapsed;
    if !collapsed.remove(&key) {
        collapsed.insert(key);
    }
    cx.notify();
}

fn heading(
    label: &'static str,
    expanded: bool,
    toggle: impl Fn(&mut WorkspaceScreen, &mut Context<WorkspaceScreen>) + 'static,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    TreeItem::new(label, label, 0)
        .branch(expanded, cx.listener(move |g, _, _, cx| toggle(g, cx)))
        .render_row(t)
        .h(px(25.))
        .pr_1()
        .font_weight(FontWeight::MEDIUM)
}

fn tree(
    g: &WorkspaceScreen,
    staged: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let sidebar = &g.session().sidebar;
    let state = &sidebar.version_control;
    let label = if staged { "Staged Changes" } else { "Changes" };
    let prefix = if staged { "staged" } else { "unstaged" };
    let expanded = !state.collapsed.contains(&(staged, label));
    let header = heading(
        label,
        expanded,
        move |g, cx| toggle(g, (staged, label), cx),
        t,
        cx,
    )
    .debug_selector(move || format!("{prefix}-{label}"))
    .child(stage_button(g, None, staged, window, cx).ml_auto());
    let group = div().flex().flex_col().child(header);
    if !expanded {
        return group;
    }
    let mut rows = div().flex().flex_col().py_1();
    let files: Vec<_> = sidebar
        .repository
        .read(cx)
        .changes
        .iter()
        .filter(|f| f.staged == staged)
        .copied()
        .collect();
    let mut last_folder = None;
    for file in files {
        let path = file.path;
        let (folder, name) = path.rsplit_once('/').unwrap();
        let key = (staged, folder);
        let open = !state.collapsed.contains(&key);
        if last_folder != Some(folder) {
            let folder_row = TreeItem::new(format!("{prefix}-{folder}"), folder, 0)
                .icon(Icon::Folder, t.chart[1])
                .branch(open, cx.listener(move |g, _, _, cx| toggle(g, key, cx)))
                .render_row(t)
                .aria_level(2)
                .debug_selector(move || format!("{prefix}-{folder}"));
            rows = rows.child(folder_row);
            last_folder = Some(folder);
        }
        if !open {
            continue;
        }
        let action = stage_button(g, Some(path), staged, window, cx);
        let selected = state.selected == Some(Selection::File(path));
        let (icon, tint) = g.sidebar.file_icon(path, t);
        let (status, description, color) = if !file.new_file {
            ("M", "Modified", t.blue())
        } else if staged {
            ("A", "Added", t.chart[2])
        } else {
            ("U", "Untracked", t.chart[2])
        };
        let row = TreeItem::new(path, name, 1)
            .icon(icon, tint)
            .selected(selected)
            .on_activate(cx.listener(move |g, _, _, cx| {
                g.session_mut().sidebar.version_control.selected = Some(Selection::File(path));
                cx.notify();
            }))
            .render_row(t)
            .aria_level(3)
            .aria_label(path)
            .aria_description(description)
            .debug_selector(move || format!("file-{name}"))
            .child(action.ml_auto())
            .child(
                meta(status, t)
                    .debug_selector(move || format!("status-{name}"))
                    .flex_none()
                    .w(px(16.))
                    .text_center()
                    .text_color(color),
            );
        rows = rows.child(row);
    }
    group.child(rows)
}

pub(super) fn commit_panel(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let files = &g.session().sidebar.repository.read(cx).changes;
    let staged = files.iter().any(|f| f.staged);
    let unstaged = files.iter().any(|f| !f.staged);
    let form = if staged || unstaged {
        composer(g, window, cx)
    } else {
        div().p(px(8.)).child(meta("Working tree clean", t))
    };
    let sections = stack()
        .id("commit-tree")
        .role(Role::Tree)
        .aria_label("Commit changes")
        .mx(px(-PANEL_INSET))
        .gap(px(6.))
        .when(staged, |s| {
            s.child(div().id("staged").child(tree(g, true, window, cx)))
        })
        .when(unstaged, |s| {
            s.child(div().id("unstaged").child(tree(g, false, window, cx)))
        });
    stack().gap(px(6.)).child(form).child(sections)
}
