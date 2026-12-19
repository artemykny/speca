use std::collections::HashSet;

use super::{CHILD_PADDING, Gallery, lines, meta, row, section, stack, title};
use components::{
    Button, ButtonGroup, ButtonSize, DropdownMenu, DropdownMenuSize, Icon, Input, InputSize,
    MenuItem, OverlayAlign, OverlaySide, Placement, Tooltip,
};
use gpui::{Context, Div, FontWeight, KeyDownEvent, Role, Window, div, prelude::*, px};

#[derive(Clone, Copy)]
struct Change {
    path: &'static str,
    new_file: bool,
    staged: bool,
}

struct Commit {
    subject: String,
    byline: &'static str,
    short_id: Option<&'static str>,
    files: Vec<&'static str>,
}

struct Repository {
    changes: Vec<Change>,
    message: String,
    collapsed: HashSet<(bool, &'static str)>,
    history: Vec<Commit>,
    selected: Option<Selection>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    File(&'static str),
    Commit(usize),
}

impl Default for Repository {
    fn default() -> Self {
        Self {
            changes: vec![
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
            ],
            collapsed: HashSet::new(),
            message: String::new(),
            history: vec![
                Commit {
                    subject: "Add receipts".into(),
                    byline: "Sam Lee · 3 days ago",
                    short_id: Some("0b15ef3"),
                    files: vec!["Product/Orders", "Design/Receipt"],
                },
                Commit {
                    subject: "Show cart totals".into(),
                    byline: "Maya Chen · Yesterday",
                    short_id: Some("62de570"),
                    files: vec!["Product/Cart", "Design/Cart drawer"],
                },
                Commit {
                    subject: "Allow guest orders".into(),
                    byline: "You · 24 min ago",
                    short_id: Some("85fc1db"),
                    files: vec!["Product/Checkout", "Product/Orders"],
                },
            ],
            selected: None,
        }
    }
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
            let trigger = button.h(px(28.)).debug_selector(|| "commit-options".into());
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
            s.child(meta("Enter a commit message.", t).text_color(t.destructive))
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
    let action = div()
        .id(verb)
        .role(Role::Button)
        .aria_label(format!("{verb} {name}"))
        .flex()
        .items_center()
        .cursor_pointer()
        .rounded(px(4.))
        .debug_selector(move || format!("{}-{name}", verb.to_lowercase()))
        .size(px(21.))
        .p_0()
        .justify_center()
        .hover(|s| s.bg(t.border))
        .child(icon.render(15., t.muted_foreground))
        .when(path.is_some(), |s| {
            s.opacity(0.).group_hover("file-row", |s| s.opacity(1.))
        })
        .focus_visible(|s| s.opacity(1.).bg(t.border))
        .on_click(cx.listener(move |g, _, _, cx| {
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
        }));
    Tooltip::new((gpui::ElementId::from(verb), name), action, label).render(t, window, cx)
}

fn tree(g: &Gallery, staged: bool, window: &mut Window, cx: &mut Context<Gallery>) -> Div {
    let t = g.theme;
    let state = g.story.state::<Repository>(cx);
    let label = if staged { "Staged Changes" } else { "Changes" };
    let action = stage_button(g, None, staged, window, cx);
    let mut group = stack().child(disclosure(g, label, staged, Some(action), cx));
    if state.read(cx).collapsed.contains(&(staged, label)) {
        return group;
    }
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
        if last_folder != Some(folder) {
            group = group.child(disclosure(g, folder, staged, None, cx));
            last_folder = Some(folder);
        }
        if state.read(cx).collapsed.contains(&(staged, folder)) {
            continue;
        }
        let action = stage_button(g, Some(path), staged, window, cx);
        let repo = state.read(cx);
        let selected = repo.selected == Some(Selection::File(path));
        let (icon, tint) = if folder == "Design" {
            (Icon::Layers, t.chart[3])
        } else {
            (Icon::Box, t.chart[2])
        };
        let (status, description, color) = if !file.new_file {
            ("M", "Modified", t.blue())
        } else if staged {
            ("A", "Added", t.chart[2])
        } else {
            ("U", "Untracked", t.chart[2])
        };
        let trigger = row("file", path, selected, t)
            .debug_selector(move || format!("file-{name}"))
            .aria_description(description)
            .h(px(22.))
            .flex_1()
            .pl(px(CHILD_PADDING + 18.))
            .pr_0()
            .child(icon.render(15., tint))
            .child(title(name))
            .on_click(cx.listener(move |g, _, _, cx| {
                g.story
                    .state::<Repository>(cx)
                    .update(cx, |state, _| state.selected = Some(Selection::File(path)));
                g.story.log(format!("Selected {path}"));
                cx.notify();
            }));
        group = group.child(
            div()
                .id(path)
                .group("file-row")
                .flex()
                .pr(px(6.))
                .items_center()
                .rounded(px(4.))
                .when_else(
                    selected,
                    |s| s.bg(t.sidebar.blend(t.selection_fill())),
                    |s| s.hover(|s| s.bg(t.secondary)),
                )
                .child(trigger)
                .child(action)
                .child(meta(status, t).w(px(16.)).text_center().text_color(color)),
        );
    }
    group
}

fn disclosure(
    g: &Gallery,
    name: &'static str,
    staged: bool,
    action: Option<gpui::Stateful<Div>>,
    cx: &mut Context<Gallery>,
) -> Div {
    let t = g.theme;
    let root = action.is_some();
    let key = (staged, name);
    let expanded = !g
        .story
        .state::<Repository>(cx)
        .read(cx)
        .collapsed
        .contains(&key);
    let caret = if expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let trigger = row(name, name, false, t)
        .aria_expanded(expanded)
        .debug_selector(move || format!("{}-{name}", if staged { "staged" } else { "unstaged" }))
        .h(px(if root { 25. } else { 22. }))
        .flex_1()
        .when(!root, |s| s.pl(px(CHILD_PADDING)))
        .child(caret.render(14., t.muted_foreground))
        .when(root, |s| s.font_weight(FontWeight::MEDIUM))
        .child(title(name))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.story.state::<Repository>(cx).update(cx, |repo, _| {
                if expanded {
                    repo.collapsed.insert(key);
                } else {
                    repo.collapsed.remove(&key);
                }
            });
            cx.notify();
        }));
    div()
        .flex()
        .items_center()
        .pr(px(4.))
        .child(trigger)
        .children(action)
}

pub(super) fn content(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> Div {
    let t = g.theme;
    let state = g.story.state::<Repository>(cx);
    let mut view = stack().gap(px(6.));
    let files = &state.read(cx).changes;
    let staged = files.iter().any(|f| f.staged);
    let unstaged = files.iter().any(|f| !f.staged);
    if staged || unstaged {
        view = view
            .child(composer(g, window, cx))
            .when(staged, |s| {
                s.child(div().id("staged").child(tree(g, true, window, cx)))
            })
            .when(unstaged, |s| {
                s.child(div().id("unstaged").child(tree(g, false, window, cx)))
            });
    } else {
        view = view.child(div().p(px(8.)).child(meta("Working tree clean", t)));
    }
    let repo = state.read(cx);
    let history = &repo.history;
    let commits = stack().children(history.iter().enumerate().rev().map(|(id, entry)| {
        let selected = repo.selected == Some(Selection::Commit(id));
        let color = if selected {
            t.blue()
        } else {
            t.muted_foreground
        };
        let details = if let Some(short_id) = entry.short_id {
            format!("{short_id} · {}", entry.byline)
        } else {
            let count = entry.files.len();
            format!(
                "{} · {count} {}",
                entry.byline,
                if count == 1 { "file" } else { "files" }
            )
        };
        row(("commit", id), entry.subject.clone(), selected, t)
            .pl(px(CHILD_PADDING))
            .debug_selector(|| format!("history-{}", entry.subject))
            .aria_description(details.clone())
            .h(px(40.))
            .child(Icon::Clock.render(15., color))
            .child(lines(entry.subject.clone(), details, t))
            .on_click(cx.listener(move |g, _, _, cx| {
                let subject = g.story.state::<Repository>(cx).update(cx, |repo, _| {
                    repo.selected = Some(Selection::Commit(id));
                    repo.history[id].subject.clone()
                });
                g.story.log(format!("Selected commit {subject}"));
                cx.notify();
            }))
    }));
    view.child(section(
        g,
        "History",
        history.len().to_string(),
        true,
        commits,
        cx,
    ))
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::super::click;
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn commit_and_dropdown_join_across_the_message_width(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, "Version control");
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
        let (gallery, cx) = crate::tests::focus_story(cx, "Version control");
        click(cx, "stage-Cart");
        click(cx, "unstage-Cart");
        click(cx, "commit");
        assert!(cx.debug_bounds("unstage-Checkout").is_some());
        click(cx, "commit-message");
        cx.simulate_input("Review");
        click(cx, "commit");
        assert!(cx.debug_bounds("history-Review").is_some());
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
        let (gallery, cx) = crate::tests::focus_story(cx, "Version control");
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
        assert!(cx.debug_bounds("history-Review all").is_some());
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
        let (_, cx) = crate::tests::focus_story(cx, "Version control");
        click(cx, "commit-message");
        cx.simulate_input("Guest checkout");
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-enter"
        } else {
            "ctrl-enter"
        });
        assert!(cx.debug_bounds("history-Guest checkout").is_some());
        assert!(cx.debug_bounds("stage-Cart").is_some());
    }

    #[gpui::test]
    fn selecting_files_and_commits_preserves_draft_without_opening_details(
        cx: &mut TestAppContext,
    ) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Version control");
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
        let before = cx.debug_bounds("history-Show cart totals");
        click(cx, "history-Allow guest orders");
        assert_eq!(cx.debug_bounds("history-Show cart totals"), before);
        gallery.update(cx, |g, cx| {
            let state = g.story.state::<Repository>(cx);
            assert!(state.read(cx).selected == Some(Selection::Commit(2)));
        });
        click(cx, "commit");
        assert!(cx.debug_bounds("history-Totals").is_some());
        click(cx, "group-History");
        assert!(cx.debug_bounds("history-Totals").is_none());
    }
}
