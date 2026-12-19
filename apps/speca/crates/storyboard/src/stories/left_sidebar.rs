mod workspace;

use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{DropdownMenu, Icon, MenuItem, Theme};
use gpui::{AnyElement, Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px};

pub(super) const PRODUCT_ENTITIES: &[&str] = &["Cart", "Checkout", "Orders"];

const BRANCHES: [&str; 2] = ["guest-checkout", "main"];

pub(super) const ACTIVITIES: [(&str, Icon); 4] = [
    (WORKSPACE.name, WORKSPACE.icon),
    (PLAN.name, PLAN.icon),
    (CHANGES.name, CHANGES.icon),
    (VERSION_CONTROL.name, VERSION_CONTROL.icon),
];

pub(super) const WORKSPACE: Story = Story::page(
    Section::Patterns,
    "Workspace",
    Icon::Folder,
    if cfg!(target_os = "macos") {
        "Option-click a folder to expand or collapse all folders."
    } else {
        "Alt-click a folder to expand or collapse all folders."
    },
    render,
)
.group("Sidebar");

pub(super) const PLAN: Story = Story::page(
    Section::Patterns,
    "Plan",
    Icon::Pencil,
    "Check which plans need input and browse the archive.",
    render,
)
.group("Sidebar");

pub(super) const CHANGES: Story = Story::page(
    Section::Patterns,
    "Changes",
    Icon::GitDiff,
    "See what needs review and which dependencies block other changes.",
    render,
)
.group("Sidebar");

pub(super) const VERSION_CONTROL: Story = Story::page(
    Section::Patterns,
    "Version control",
    Icon::Branch,
    "Switch branches and inspect their recent commits.",
    render,
)
.group("Sidebar");

type Selection = [Option<&'static str>; BRANCHES.len()];

fn select(g: &mut Gallery, item: &'static str, cx: &mut Context<Gallery>) {
    g.story.state::<Selection>(cx).update(cx, |selection, _| {
        selection[g.story.value("branch")] = Some(item);
    });
    g.story.log(format!("Selected {item}"));
    cx.notify();
}

fn switch_branch(g: &mut Gallery, branch: &usize, _: &mut Window, cx: &mut Context<Gallery>) {
    g.story.set("branch", *branch);
    g.story.log(format!("Switched to {}", BRANCHES[*branch]));
    cx.notify();
}

fn project(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let t = g.theme;
    let current = g.story.value("branch");
    let trigger = button("branch-picker", t)
        .debug_selector(|| "branch-picker".into())
        .aria_label(format!("Switch branch, currently {}", BRANCHES[current]))
        .p(px(8.))
        .child(Icon::Box.render(18., t.muted_foreground))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child("Storefront"),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(t.muted_foreground)
                        .child(BRANCHES[current]),
                ),
        )
        .child(Icon::ChevronDown.render(12., t.muted_foreground));
    let branches = BRANCHES
        .into_iter()
        .enumerate()
        .map(|(i, name)| MenuItem::new(i, name).radio(current == i));
    DropdownMenu::new("branches", trigger, branches)
        .on_select(cx.listener(switch_branch))
        .render(t, window, cx)
}

fn render(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let name = g.story.definition.name;
    let branch = g.story.value("branch");
    let selected = g.story.state::<Selection>(cx).read(cx)[branch].or(match name {
        "Workspace" => Some("Product/Cart"),
        "Plan" if branch == 0 => Some("Guest checkout"),
        "Changes" if branch == 0 => Some("Payment form"),
        _ => None,
    });
    let t = g.theme;
    let panel = div()
        .id(name)
        .role(Role::Navigation)
        .aria_label(name)
        .debug_selector(|| "sidebar-navigation".into())
        .size_full()
        .flex()
        .flex_col()
        .bg(t.sidebar)
        .text_color(t.foreground);
    let panel = if name == WORKSPACE.name {
        panel.child(workspace::tree(g, selected, window, cx))
    } else {
        panel
            .text_size(px(13.))
            .line_height(px(19.))
            .px_2()
            .pb_2()
            .gap_2()
            .child(lists(g, name, selected, cx))
            .child(project(g, window, cx))
    };
    div()
        .size_full()
        .debug_selector(move || format!("sidebar-{name}"))
        .child(panel)
        .into_any_element()
}

fn button(label: &'static str, t: Theme) -> Stateful<Div> {
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .rounded(px(Theme::RADIUS_MD))
        .hover(|s| s.bg(t.accent))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
}

fn lists(g: &Gallery, name: &str, selected: Option<&str>, cx: &Context<Gallery>) -> Stateful<Div> {
    let t = g.theme;
    let branch = g.story.value("branch");
    let group = |label, icon: Icon, rows: &[(&'static str, &'static str)]| {
        let items = rows.iter().map(|&(name, detail)| {
            button(name, t)
                .debug_selector(move || format!("open-{name}"))
                .aria_description(detail)
                .aria_selected(selected == Some(name))
                .px_2()
                .h(px(48.))
                .when(selected == Some(name), |s| s.bg(t.accent))
                .child(icon.render(16., t.muted_foreground))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().font_weight(FontWeight::MEDIUM).child(name))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(t.muted_foreground)
                                .child(detail),
                        ),
                )
                .on_click(cx.listener(move |g, _, _, cx| select(g, name, cx)))
        });
        section(g, label, items, cx)
    };
    let list = div()
        .id("groups")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_3()
        .py_2();
    match name {
        "Plan" => list
            .when(branch == 0, |s| {
                s.child(group(
                    "In progress",
                    Icon::Pencil,
                    &[
                        ("Guest checkout", "Ready for review"),
                        ("Save a cart", "2 open questions"),
                    ],
                ))
            })
            .child(group(
                "Archived",
                Icon::CheckCircle,
                &[
                    ("Email receipts", "Approved yesterday"),
                    ("Cart totals", "Approved 3 days ago"),
                ],
            )),
        "Changes" if branch == 0 => list
            .child(group(
                "Ready for review",
                Icon::GitDiff,
                &[
                    ("Payment form", "Guest payment fields"),
                    ("Cart drawer", "Checkout as a guest"),
                ],
            ))
            .child(group(
                "Waiting",
                Icon::Clock,
                &[
                    ("Receipt", "Needs Payment form"),
                    ("Order emails", "Needs Receipt"),
                ],
            )),
        "Changes" => list.child(empty("No changes to review on main.", t)),
        "Version control" => {
            let commits = [
                ("Allow guest orders", "85fc1db · Checkout"),
                ("Show cart totals", "62de570 · Cart"),
                ("Add receipts", "0b15ef3 · Orders"),
            ];
            let branches = BRANCHES.into_iter().enumerate().map(|(i, name)| {
                let active = branch == i;
                button(name, t)
                    .debug_selector(move || format!("branch-{name}"))
                    .aria_selected(active)
                    .px_2()
                    .h(px(34.))
                    .child(Icon::Branch.render(16., t.muted_foreground))
                    .child(div().flex_1().min_w_0().truncate().child(name))
                    .when(active, |s| {
                        s.bg(t.accent).child(Icon::Check.render(14., t.foreground))
                    })
                    .on_click(cx.listener(move |g, _, w, cx| switch_branch(g, &i, w, cx)))
            });
            list.child(section(g, "Branches", branches, cx))
                .child(group("History", Icon::Clock, &commits[branch..]))
        }
        _ => unreachable!(),
    }
}

fn section(
    g: &Gallery,
    label: &'static str,
    items: impl ExactSizeIterator<Item = Stateful<Div>>,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let t = g.theme;
    let expanded = g.story.value_or(label, 1) != 0;
    let caret = if expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let heading = button(label, t)
        .debug_selector(move || format!("group-{label}"))
        .aria_expanded(expanded)
        .px_2()
        .h(px(28.))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.muted_foreground)
        .child(caret.render(12., t.muted_foreground))
        .child(div().min_w_0().flex_1().truncate().child(label))
        .child(items.len().to_string())
        .on_click(cx.listener(move |g, _, _, cx| {
            g.story.set(label, (!expanded).into());
            cx.notify();
        }));
    div()
        .id(label)
        .role(Role::Group)
        .aria_label(label)
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(2.))
        .child(heading)
        .when(expanded, |s| s.children(items))
}

fn empty(message: &'static str, t: Theme) -> Stateful<Div> {
    div()
        .id("empty")
        .role(Role::Status)
        .debug_selector(|| "sidebar-empty".into())
        .px_2()
        .py_2()
        .text_color(t.muted_foreground)
        .child(message)
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn branch_selection_filters_history_and_restores_the_selected_commit(
    cx: &mut gpui::TestAppContext,
) {
    let (gallery, cx) = crate::tests::focus_story(cx, VERSION_CONTROL.name);
    let click = |cx: &mut gpui::VisualTestContext, selector: &'static str| {
        let bounds = cx.debug_bounds(selector).expect(selector);
        cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    };
    click(cx, "open-Allow guest orders");
    click(cx, "branch-main");
    assert!(cx.debug_bounds("open-Allow guest orders").is_none());
    click(cx, "open-Add receipts");
    click(cx, "branch-picker");
    cx.simulate_keystrokes("home enter");
    assert!(cx.debug_bounds("open-Allow guest orders").is_some());
    gallery.update(cx, |g, cx| {
        assert_eq!(
            *g.story.state::<Selection>(cx).read(cx),
            [Some("Allow guest orders"), Some("Add receipts")]
        );
    });
    click(cx, "group-History");
    assert!(cx.debug_bounds("open-Add receipts").is_none());
}
