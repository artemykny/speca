mod actions;
mod history;
mod local_branches;

pub(super) use local_branches::branch_panel;

use std::collections::{HashMap, HashSet};

use super::{Gallery, PANEL_INSET, branches, meta, stack, workspace};
use components::{
    Button, ButtonGroup, ButtonSize, DropdownMenu, DropdownMenuSize, Field, Icon, Input, InputSize,
    MenuItem, OverlayAlign, OverlaySide, Placement, Theme, Tooltip, TreeItem,
};
use gpui::{
    Context, Div, Entity, FontWeight, KeyDownEvent, Role, Stateful, Window, div, prelude::*, px,
};

#[derive(Clone, Copy)]
struct Change {
    path: &'static str,
    new_file: bool,
    staged: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct Commit {
    subject: String,
    byline: &'static str,
    short_id: Option<&'static str>,
    files: Vec<&'static str>,
}

#[derive(Default)]
struct Repository {
    changes: Vec<Change>,
    message: String,
    collapsed: HashSet<(bool, &'static str)>,
    history: Vec<Commit>,
    // Each open commit owns the paths collapsed in its file tree.
    expanded_commits: HashMap<usize, HashSet<&'static str>>,
    selected: Option<Selection>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    File(&'static str),
    Commit(usize),
}

impl Repository {
    fn sample(name: &str) -> Self {
        let changes = if name == "guest-checkout" {
            vec![
                Change {
                    path: "Product/Checkout",
                    new_file: false,
                    staged: true,
                },
                Change {
                    path: "Product/Cart",
                    new_file: false,
                    staged: false,
                },
                Change {
                    path: "Product/Orders",
                    new_file: false,
                    staged: false,
                },
                Change {
                    path: "Design/Payment form",
                    new_file: true,
                    staged: false,
                },
            ]
        } else {
            Vec::new()
        };
        let sample = |short_id, subject: &str, byline, files| Commit {
            subject: subject.into(),
            byline,
            short_id: Some(short_id),
            files,
        };
        let mut history = vec![
            sample(
                "26e871c",
                "Define checkout",
                "Sam Lee · 12 days ago",
                vec!["Product/Checkout"],
            ),
            sample(
                "c77ab05",
                "Add the cart drawer",
                "Maya Chen · 9 days ago",
                vec!["Product/Cart", "Design/Cart drawer"],
            ),
            sample(
                "41b8e3f",
                "Validate payment fields",
                "You · 6 days ago",
                vec!["Design/Payment form"],
            ),
            sample(
                "0b15ef3",
                "Add receipts",
                "Sam Lee · 3 days ago",
                vec!["Product/Orders", "Design/Receipt"],
            ),
            sample(
                "62de570",
                "Show cart totals",
                "Maya Chen · Yesterday",
                vec!["Product/Cart", "Design/Cart drawer"],
            ),
        ];
        let tip = match name {
            "guest-checkout" => Some((
                "85fc1db",
                "Allow guest orders",
                vec!["Product/Checkout", "Product/Orders"],
            )),
            "order-emails" => Some((
                "29142df",
                "Send order summaries",
                vec!["Product/Emails/Order emails"],
            )),
            "saved-carts" => Some(("f9ba1a0", "Save cart items", vec!["Product/Cart"])),
            "delivery-estimates" => Some((
                "99f72c0",
                "Estimate delivery",
                vec!["Product/Checkout/Delivery options"],
            )),
            _ => None,
        };
        if let Some((hash, subject, files)) = tip {
            history.push(sample(hash, subject, "You · 24 min ago", files));
        }
        Self {
            changes,
            history,
            ..Self::default()
        }
    }
}

fn repository(g: &Gallery, index: usize, cx: &mut Context<Gallery>) -> Entity<Repository> {
    let name = branches::list(g, cx).read(cx).local[&index].name.clone();
    g.story
        .state_with_in(index, cx, || Repository::sample(&name))
}

fn commit(g: &mut Gallery, all: bool, cx: &mut Context<Gallery>) {
    let subject = g.story.state::<Repository>(cx).update(cx, |repo, _| {
        if repo.message.trim().is_empty() || !repo.changes.iter().any(|file| all || file.staged) {
            return None;
        }
        let subject = repo.message.trim().to_owned();
        let files = repo
            .changes
            .iter()
            .filter(|file| all || file.staged)
            .map(|file| file.path)
            .collect();
        repo.changes.retain(|file| !all && !file.staged);
        repo.message.clear();
        repo.selected = Some(Selection::Commit(repo.history.len()));
        repo.history.push(Commit {
            subject: subject.clone(),
            byline: "You · Just now",
            short_id: None,
            files,
        });
        Some(subject)
    });
    if let Some(subject) = subject {
        g.story.set("History", 1);
        g.story.log(format!("Committed {subject}"));
        cx.notify();
    }
}

fn composer(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> Div {
    let t = g.theme;
    let state = g.story.state::<Repository>(cx);
    let repo = state.read(cx);
    let staged = repo.changes.iter().any(|file| file.staged);
    let message = repo.message.clone();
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
    let invalid = g.story.enabled("missing-message");
    let input = Input::new("commit-message", message)
        .size(InputSize::Small)
        .focus_handle(&focus)
        .placeholder(format!("Message ({shortcut})"))
        .invalid(invalid)
        .on_change(cx.listener(|g, text: &String, _, cx| {
            g.story
                .state::<Repository>(cx)
                .update(cx, |repo, _| repo.message.clone_from(text));
            g.story.set("missing-message", 0);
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
                    g.story.set("missing-message", empty.into());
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
                g.story.set("missing-message", 1);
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
                    MenuItem::new(1, "Commit all").disabled(empty),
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
    g: &Gallery,
    path: Option<&'static str>,
    staged: bool,
    window: &mut Window,
    cx: &mut Context<Gallery>,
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
        g.story.state::<Repository>(cx).update(cx, |repo, _| {
            for file in &mut repo.changes {
                if path.is_none_or(|p| p == file.path) {
                    file.staged = !staged;
                }
            }
            // Reveal the destination without expanding unrelated folders.
            repo.collapsed.retain(|&(group, item)| {
                group == staged
                    || path.is_some_and(|path| {
                        item != "Staged Changes" && item != "Changes" && !path.starts_with(item)
                    })
            });
        });
        g.story.set("missing-message", 0);
        g.story.log(format!("{verb} {name}"));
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

fn toggle(g: &mut Gallery, key: (bool, &'static str), cx: &mut Context<Gallery>) {
    g.story.state::<Repository>(cx).update(cx, |repo, _| {
        if !repo.collapsed.remove(&key) {
            repo.collapsed.insert(key);
        }
    });
    cx.notify();
}

fn heading(
    label: &'static str,
    expanded: bool,
    toggle: impl Fn(&mut Gallery, &mut Context<Gallery>) + 'static,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    TreeItem::new(label, label, 0)
        .branch(expanded, cx.listener(move |g, _, _, cx| toggle(g, cx)))
        .render_row(t)
        .h(px(25.))
        .pr_1()
        .font_weight(FontWeight::MEDIUM)
}

fn tree(g: &Gallery, staged: bool, window: &mut Window, cx: &mut Context<Gallery>) -> Div {
    let t = g.theme;
    let state = g.story.state::<Repository>(cx);
    let label = if staged { "Staged Changes" } else { "Changes" };
    let prefix = if staged { "staged" } else { "unstaged" };
    let expanded = !state.read(cx).collapsed.contains(&(staged, label));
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
    let files: Vec<_> = state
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
        let open = !state.read(cx).collapsed.contains(&key);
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
        let selected = state.read(cx).selected == Some(Selection::File(path));
        let (icon, tint) = workspace::file_icon(path, t);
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
                g.story
                    .state::<Repository>(cx)
                    .update(cx, |state, _| state.selected = Some(Selection::File(path)));
                g.story.log(format!("Selected {path}"));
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

pub(super) fn commit_panel(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> Div {
    let t = g.theme;
    let state = repository(g, g.story.scope(), cx);
    let files = &state.read(cx).changes;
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

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::super::click;
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn section_headers_and_rows_share_columns(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, "Commit");
        let mut bounds = |id| cx.debug_bounds(id).expect(id);
        let caret = bounds("disclosure-staged-Product").center().x;
        let title = bounds("tree-label-Staged Changes").left();
        let status = bounds("status-Checkout").center().x;
        for (arrow, label, action) in [
            (
                "disclosure-Staged Changes",
                "tree-label-Staged Changes",
                "unstage-all",
            ),
            ("disclosure-Changes", "tree-label-Changes", "stage-all"),
        ] {
            assert_eq!(bounds(arrow).center().x, caret);
            assert_eq!(bounds(label).left(), title);
            assert_eq!(bounds(action).center().x, status);
        }
    }

    #[gpui::test]
    fn commit_and_dropdown_join_across_the_message_width(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, "Commit");
        let message = cx.debug_bounds("commit-message").unwrap();
        let commit = cx.debug_bounds("commit").unwrap();
        let options = cx.debug_bounds("commit-options").unwrap();
        assert_eq!(message.size.height, px(28.));
        assert_eq!(commit.size.height, message.size.height);
        assert_eq!(options.size.height, commit.size.height);
        assert_eq!(options.size.width, px(24.));
        assert_eq!(commit.left(), message.left());
        assert_eq!(commit.right(), options.left());
        assert_eq!(commit.top(), options.top());
        assert_eq!(options.right(), message.right());
    }

    #[gpui::test]
    fn commit_includes_only_staged_files_and_clears_the_message(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Commit");
        click(cx, "stage-Cart");
        gallery.update(cx, |g, cx| {
            assert!(g.story.state::<Repository>(cx).read(cx).selected.is_none());
        });
        click(cx, "unstage-Cart");
        click(cx, "commit");
        assert!(cx.debug_bounds("unstage-Checkout").is_some());
        click(cx, "commit-message");
        cx.simulate_input("Review");
        click(cx, "commit");
        assert!(cx.debug_bounds("group-History").is_none());
        assert!(cx.debug_bounds("unstage-Checkout").is_none());
        assert!(cx.debug_bounds("stage-Cart").is_some());
        gallery.update(cx, |g, cx| {
            let state = g.story.state::<Repository>(cx);
            let repo = state.read(cx);
            assert!(repo.message.is_empty());
            assert_eq!(repo.history.last().unwrap().files, ["Product/Checkout"]);
        });
    }

    #[gpui::test]
    fn staging_groups_and_commit_menu_track_the_current_files(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Commit");
        click(cx, "staged-Product");
        assert!(cx.debug_bounds("file-Checkout").is_none());
        assert!(cx.debug_bounds("file-Cart").is_some());
        click(cx, "stage-all");
        assert!(cx.debug_bounds("unstage-Payment form").is_some());
        assert!(cx.debug_bounds("unstaged-Changes").is_none());
        click(cx, "unstage-all");
        assert!(cx.debug_bounds("staged-Staged Changes").is_none());
        click(cx, "commit-message");
        cx.simulate_input("Review all");
        click(cx, "commit-options");
        for row in ["menu-0-row-0", "menu-0-row-1"] {
            assert_eq!(cx.debug_bounds(row).unwrap().size.height, px(24.));
        }
        cx.simulate_keystrokes("end enter");
        assert!(cx.debug_bounds("commit-message").is_none());
        assert!(cx.debug_bounds("group-History").is_none());
        gallery.update(cx, |g, cx| {
            assert_eq!(
                g.story
                    .state::<Repository>(cx)
                    .read(cx)
                    .history
                    .last()
                    .unwrap()
                    .files
                    .len(),
                4
            );
        });
    }

    #[gpui::test]
    fn shortcut_commits_staged_edits_only(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, "Commit");
        click(cx, "commit-message");
        cx.simulate_input("Guest checkout");
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-enter"
        } else {
            "ctrl-enter"
        });
        assert!(cx.debug_bounds("unstage-Checkout").is_none());
        assert!(cx.debug_bounds("stage-Cart").is_some());
    }

    #[gpui::test]
    fn inspecting_commit_files_preserves_the_draft(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Workspace screen");
        click(cx, "activity-Commit");
        assert!(cx.debug_bounds("branch-picker").is_none());
        click(cx, "commit-message");
        cx.simulate_input("Totals");
        let cart = cx.debug_bounds("file-Cart").unwrap();
        click(cx, "file-Checkout");
        assert_eq!(cx.debug_bounds("file-Cart"), Some(cart));
        gallery.update(cx, |g, cx| {
            let state = g.story.state::<Repository>(cx);
            assert!(state.read(cx).selected == Some(Selection::File("Product/Checkout")));
        });
        click(cx, "activity-Branches");
        assert!(cx.debug_bounds("commit-message").is_none());
        click(cx, "history-Allow guest orders");
        assert!(cx.debug_bounds("history-file-5-Product/Orders").is_some());
        gallery.update(cx, |g, cx| {
            let state = g.story.state::<Repository>(cx);
            let repo = state.read(cx);
            assert!(repo.selected == Some(Selection::Commit(repo.history.len() - 1)));
        });
        click(cx, "activity-Commit");
        click(cx, "commit");
        click(cx, "activity-Branches");
        assert!(cx.debug_bounds("history-Totals").is_some());
        click(cx, "history-Totals");
        assert!(cx.debug_bounds("history-file-6-Product/Checkout").is_some());
        assert!(cx.debug_bounds("history-file-6-Product/Orders").is_none());
        click(cx, "history-file-6-Product/Checkout");
        assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
        click(cx, "group-History");
        assert!(cx.debug_bounds("history-Totals").is_none());
        assert!(cx.debug_bounds("history-file-6-Product/Checkout").is_none());
    }
}
