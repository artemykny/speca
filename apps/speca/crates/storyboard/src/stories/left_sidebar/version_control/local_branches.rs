use super::{
    Gallery, Repository, actions,
    branches::{self, Branch, Branches},
    heading,
    history::history,
    repository, stack,
};
use components::{
    Button, Dialog, DialogAction, Field, Icon, Input, Label, Select, Tooltip, TreeItem, UiText,
};
use gpui::{AnyElement, Context, Div, Pixels, Role, Window, div, prelude::*, px};

#[derive(Clone, Default)]
struct Draft {
    name: String,
    source: usize,
}

fn validate(name: &str, branches: &Branches) -> Result<(), &'static str> {
    if name.is_empty() {
        return Err("Enter a branch name.");
    }
    if name == "HEAD"
        || name.starts_with('-')
        || name.ends_with('.')
        || name.contains("..")
        || name.contains("@{")
        || name.contains(['~', '^', ':', '?', '*', '[', '\\'])
        || name.chars().any(|c| c.is_whitespace() || c.is_control())
        || name
            .split('/')
            .any(|p| p.is_empty() || p.starts_with('.') || p.ends_with(".lock"))
    {
        return Err("Enter a valid branch name.");
    }
    for branch in branches.local.values() {
        let other = branch.name.as_ref();
        if name == other {
            return Err("This branch already exists.");
        }
        if name.strip_prefix(other).is_some_and(|s| s.starts_with('/'))
            || other.strip_prefix(name).is_some_and(|s| s.starts_with('/'))
        {
            return Err("This name conflicts with another branch.");
        }
    }
    Ok(())
}

fn set_draft(g: &Gallery, value: Option<Draft>, cx: &mut Context<Gallery>) {
    g.story
        .state_in::<Option<Draft>>(0, cx)
        .update(cx, |draft, _| *draft = value);
    cx.notify();
}

fn create(g: &mut Gallery, draft: &Draft, cx: &mut Context<Gallery>) {
    let list = branches::list(g, cx);
    let name = draft.name.trim();
    let history = repository(g, draft.source, cx).read(cx).history.clone();
    let index = list.update(cx, |branches, _| {
        branches.add(Branch::new(name.to_owned(), true))
    });
    g.story.state_with_in(index, cx, || Repository {
        history,
        ..Repository::default()
    });
    g.story.set("History", 1);
    g.story.log(format!("Created {name}"));
    branches::switch(g, index, cx);
}

fn new_branch_dialog(
    g: &Gallery,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Option<AnyElement> {
    let t = g.theme;
    let draft = g.story.state_in::<Option<Draft>>(0, cx).read(cx).clone()?;
    let list = branches::list(g, cx);
    let name = draft.name.trim();
    let error = validate(name, list.read(cx)).err();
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
        .placeholder("e.g. checkout-validation")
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
    let base = repository(g, source, cx);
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

pub(in crate::stories::left_sidebar) fn branch_panel(
    g: &Gallery,
    width: Pixels,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Div {
    let t = g.theme;
    let list = branches::list(g, cx);
    let selected = list.read(cx).inspecting.unwrap_or(g.story.scope());
    let plus = Button::icon_action(
        "new-branch",
        "New branch",
        Icon::Plus.render(15., t.muted_foreground),
    )
    .hover_bg(t.border)
    .on_click(cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        g.story.set("Local branches", 1);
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
    let expanded = g.story.value_or("Local branches", 1) != 0;
    let header = heading(
        "Local branches",
        expanded,
        move |g, cx| {
            g.story.set("Local branches", (!expanded).into());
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
            let current = index == g.story.scope();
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

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::{stories::left_sidebar::click, tests::focus_story};
    use gpui::{TestAppContext, size};

    fn open_dialog(cx: &mut gpui::VisualTestContext) {
        click(cx, "new-branch");
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("dialog-panel").is_some());
    }

    #[gpui::test]
    fn inspect_an_inactive_branch_then_create_from_its_history(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, "Workspace screen");
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.run_until_parked();
        click(cx, "activity-Commit");
        click(cx, "commit-message");
        cx.simulate_input("Original draft");
        click(cx, "activity-Branches");
        click(cx, "tree-item-local-delivery-estimates");
        assert!(cx.debug_bounds("history-Estimate delivery").is_some());
        assert!(cx.debug_bounds("history-Allow guest orders").is_none());
        assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
        open_dialog(cx);
        cx.simulate_input("shipping-fees");
        cx.simulate_keystrokes("enter");
        assert!(cx.debug_bounds("branch-name").is_none());
        assert!(cx.debug_bounds("tree-item-local-shipping-fees").is_some());
        assert!(cx.debug_bounds("history-Estimate delivery").is_some());
        gallery.update(cx, |g, cx| {
            let branch = branches::current(g, cx);
            assert!(branch.active);
            assert_eq!(branch.name.as_ref(), "shipping-fees");
            assert!(
                repository(g, g.story.scope(), cx)
                    .read(cx)
                    .changes
                    .is_empty()
            );
        });
        click(cx, "activity-Workspace");
        assert!(
            cx.debug_bounds("tree-item-branch-delivery-estimates")
                .is_none()
        );
        assert!(cx.debug_bounds("tree-item-branch-shipping-fees").is_some());
        click(cx, "tree-item-branch-guest-checkout");
        click(cx, "activity-Commit");
        assert!(cx.debug_bounds("unstage-Checkout").is_some());
        click(cx, "commit");
        click(cx, "activity-Branches");
        assert!(cx.debug_bounds("history-Original draft").is_some());
        click(cx, "tree-item-local-shipping-fees");
        assert!(cx.debug_bounds("history-Original draft").is_none());
    }

    #[gpui::test]
    fn create_validates_names_and_cancel_preserves_selection(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, "Branches");
        open_dialog(cx);
        cx.simulate_input("main");
        cx.simulate_keystrokes("enter");
        assert!(cx.debug_bounds("branch-error").is_some());
        click(cx, "branch-name");
        cx.simulate_keystrokes("escape");
        assert!(cx.debug_bounds("branch-name").is_none());
        gallery.read_with(cx, |g, _| assert_eq!(g.story.scope(), 0));
        open_dialog(cx);
        cx.simulate_input("checkout/taxes");
        cx.simulate_keystrokes("enter");
        assert!(cx.debug_bounds("tree-item-local-checkout/taxes").is_some());
        assert!(cx.debug_bounds("history-Allow guest orders").is_some());
        gallery.update(cx, |g, cx| {
            let state = repository(g, g.story.scope(), cx);
            assert!(state.read(cx).changes.is_empty());
            assert!(state.read(cx).message.is_empty());
        });
    }

    #[gpui::test]
    fn new_branch_dialog_can_change_the_starting_branch(cx: &mut TestAppContext) {
        let (_, cx) = focus_story(cx, "Workspace screen");
        cx.simulate_resize(size(px(820.), px(600.)));
        cx.run_until_parked();
        click(cx, "activity-Branches");
        let row = cx.debug_bounds("tree-item-local-main").unwrap();
        open_dialog(cx);
        assert_eq!(cx.debug_bounds("tree-item-local-main"), Some(row));
        let panel = cx.debug_bounds("dialog-panel").unwrap();
        let name = cx.debug_bounds("branch-name").unwrap();
        let source = cx.debug_bounds("branch-source").unwrap();
        assert_eq!(panel.center().x, px(410.));
        assert_eq!(name.left(), source.left());
        assert_eq!(name.right(), source.right());
        cx.simulate_input("shipping-fees");
        click(cx, "branch-source");
        click(cx, "picker-option-4");
        click(cx, "branch-name");
        cx.simulate_keystrokes("enter");
        assert!(cx.debug_bounds("history-Estimate delivery").is_some());
        assert!(cx.debug_bounds("tree-item-local-shipping-fees").is_some());
    }

    #[gpui::test]
    fn local_branch_selection_tracks_the_active_workspace(cx: &mut TestAppContext) {
        let (_, cx) = focus_story(cx, "Workspace screen");
        click(cx, "activity-Branches");
        click(cx, "tree-item-local-saved-carts");
        assert!(cx.debug_bounds("entity-Product/Cart").is_some());
        assert!(cx.debug_bounds("history-Save cart items").is_some());
        click(cx, "activity-Workspace");
        click(cx, "tree-item-branch-guest-checkout");
        click(cx, "activity-Branches");
        assert!(cx.debug_bounds("history-Allow guest orders").is_some());
        assert!(cx.debug_bounds("history-Save cart items").is_none());
    }
}
