pub(super) mod branches;
mod version_control;
mod workspace;

pub(super) use workspace::{ENTRIES, file_name};

use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{Collapsible, Icon, Item, Theme, Tooltip, UiText};
use gpui::{
    AnyElement, Context, Div, FontWeight, Role, SharedString, Stateful, Window, div, prelude::*,
    px, relative,
};

pub(super) const PRODUCT_ENTITIES: &[&str] = &["Cart", "Checkout", "Orders"];

pub(super) const CHILD_PADDING: f32 = 14.;
const PANEL_INSET: f32 = 6.;

pub(super) const ACTIVITIES: [(&str, Icon); 5] = [
    (WORKSPACE.name, WORKSPACE.icon),
    (PLAN.name, PLAN.icon),
    (CHANGES.name, CHANGES.icon),
    (COMMIT.name, COMMIT.icon),
    (BRANCHES.name, BRANCHES.icon),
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
    "Find plans that need input, drafts and archived requests.",
    render,
)
.group("Sidebar");

pub(super) const CHANGES: Story = Story::page(
    Section::Patterns,
    "Changes",
    Icon::GitDiff,
    "Follow each propagation iteration and see what is waiting to refresh.",
    render,
)
.group("Sidebar");

pub(super) const COMMIT: Story = Story::page(
    Section::Patterns,
    "Commit",
    Icon::CheckCircle,
    "Stage files and commit changes on the current branch.",
    render,
)
.group("Sidebar");

pub(super) const BRANCHES: Story = Story::page(
    Section::Patterns,
    "Branches",
    Icon::Branch,
    "Expand a commit to see its affected files. Right-click a local branch to manage it.",
    render,
)
.group("Sidebar");

type Selections = [Option<&'static str>; ACTIVITIES.len()];
pub(super) type SelectFile = fn(&mut Gallery, &'static str, &mut Context<Gallery>);

fn selection(g: &Gallery, cx: &mut Context<Gallery>) -> Option<&'static str> {
    g.story.state::<Selections>(cx).read(cx)[g.story.value("activity")]
}

fn select(g: &mut Gallery, item: &'static str, cx: &mut Context<Gallery>) {
    g.story.state::<Selections>(cx).update(cx, |selections, _| {
        selections[g.story.value("activity")] = Some(item);
    });
    g.story.log(format!("Selected {item}"));
    cx.notify();
}

fn render(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let selected = selection(g, cx).or_else(|| branches::tabs(g, cx).first().copied());
    panel(g, g.story.definition.name, selected, select, window, cx)
}

pub(super) fn panel(
    g: &Gallery,
    name: &'static str,
    file: Option<&'static str>,
    on_select: SelectFile,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> AnyElement {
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
        let branches = branches::selector(g, window, cx);
        let files = workspace::tree(g, file, on_select, window, cx);
        panel
            .child(
                tree_section("Active branches", branches, t)
                    .flex_none()
                    .max_h(relative(0.48))
                    .border_b_1()
                    .border_color(t.border.opacity(0.65)),
            )
            .child(tree_section("Files", files, t).flex_1())
    } else if name == BRANCHES.name {
        let gallery = cx.entity();
        panel.child(gpui::container_query(move |size, window, cx| {
            gallery.update(cx, |g, cx| {
                version_control::branch_panel(g, size.width, window, cx)
            })
        }))
    } else {
        let selected = selection(g, cx);
        let body = match name {
            "Plan" => plans(g, selected.or(Some("Guest checkout")), cx),
            "Changes" => changes(g, selected.or(Some("Payment form")), window, cx),
            "Commit" => version_control::commit_panel(g, window, cx),
            _ => unreachable!(),
        };
        panel
            .compact_text()
            .overflow_y_scroll()
            .px(px(PANEL_INSET))
            .py(px(5.))
            .child(body)
    };
    div()
        .size_full()
        .debug_selector(move || format!("sidebar-{name}"))
        .child(panel)
        .into_any_element()
}

fn tree_section(label: &'static str, tree: Stateful<Div>, t: Theme) -> Div {
    let heading = div()
        .id(label)
        .role(Role::Heading)
        .aria_level(2)
        .aria_label(label)
        .debug_selector(move || format!("heading-{label}"))
        .flex_none()
        .px(px(12.))
        .pt(px(6.))
        .meta_text()
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.muted_foreground)
        .child(label);
    div()
        .flex()
        .flex_col()
        .min_h_0()
        .child(heading)
        .child(tree.aria_label(label))
}

pub(super) fn stack() -> Div {
    div().flex().flex_col().flex_none().min_w_0().gap(px(1.))
}

pub(super) fn meta(text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .min_w_0()
        .truncate()
        .compact_meta_text()
        .text_color(t.muted_foreground)
        .child(text.into())
}

fn section(
    g: &Gallery,
    label: &'static str,
    summary: impl Into<SharedString>,
    initially_open: bool,
    body: impl IntoElement,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let expanded = g.story.value_or(label, initially_open.into()) != 0;
    stack()
        .id(label)
        .role(Role::Group)
        .aria_label(label)
        .child(group_heading(g, label, summary, expanded, cx))
        .when(expanded, |s| s.child(body))
}

pub(super) fn group_heading(
    g: &Gallery,
    label: &'static str,
    summary: impl Into<SharedString>,
    expanded: bool,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let t = g.theme;
    Collapsible::new(label, label, expanded)
        .on_change(cx.listener(move |g, open: &bool, _, cx| {
            g.story.set(label, (*open).into());
            g.story.log(format!(
                "{} {label}",
                if *open { "Expanded" } else { "Collapsed" }
            ));
            cx.notify();
        }))
        .render_compact_trigger(t)
        .debug_selector(move || format!("group-{label}"))
        .h(px(25.))
        .gap(px(4.))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.muted_foreground)
        .child(
            meta(summary, t)
                .flex_1()
                .text_right()
                .text_size(px(11.))
                .font_weight(FontWeight::NORMAL),
        )
}

#[cfg(all(test, debug_assertions))]
pub(super) fn click(cx: &mut gpui::VisualTestContext, selector: &'static str) {
    let target = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_click(target, gpui::Modifiers::none());
}

fn plans(g: &Gallery, selected: Option<&str>, cx: &mut Context<Gallery>) -> Div {
    let branches = branches::list(g, cx);
    let local = &branches.read(cx).local;
    let t = g.theme;
    let item = |name: &'static str, detail: String, icon: Icon, color| {
        choice(
            name,
            Item::compact(name, icon, color).description(detail),
            selected,
            t,
            cx,
        )
        .pl(px(CHILD_PADDING))
    };
    let active = local
        .iter()
        .filter(|&(&id, _)| g.story.definition.name == PLAN.name || id == g.story.scope())
        .filter_map(|(_, branch)| branch.plan)
        .map(|plan| {
            let (name, detail, icon, color) = plan.row(t);
            item(name, detail, icon, color)
        })
        .collect::<Vec<_>>();
    let draft = item(
        "Delivery estimates",
        "Cart and Checkout".into(),
        Icon::Pencil,
        t.muted_foreground,
    );
    let archived = stack().children(
        [("Cart totals", "Dec 18"), ("Email receipts", "Dec 16")]
            .into_iter()
            .map(|(name, date)| {
                let item = Item::compact(name, Icon::CheckCircle, t.chart[2]).action(meta(date, t));
                choice(name, item, selected, t, cx)
                    .pl(px(CHILD_PADDING))
                    .h(px(26.))
                    .aria_description(date)
            }),
    );
    stack()
        .gap(px(8.))
        .child(
            choice(
                "New plan",
                Item::compact("New plan", Icon::Plus, t.blue()),
                selected,
                t,
                cx,
            )
            .h(px(26.))
            .aria_description("Start a plan"),
        )
        .when(!active.is_empty(), |s| {
            s.child(section(
                g,
                "Needs input",
                active.len().to_string(),
                true,
                stack().children(active),
                cx,
            ))
        })
        .child(section(g, "Drafts", "1", true, draft, cx))
        .child(section(g, "Archived", "2", true, archived, cx))
}

fn changes(
    g: &Gallery,
    selected: Option<&str>,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Div {
    let t = g.theme;
    let branch = branches::current(g, cx);
    let mut file =
        |name: &'static str, status: &'static str, detail: &'static str, icon: Icon, color| {
            let item = Item::compact(name, icon, color).action(meta(status, t));
            let trigger = choice(name, item, selected, t, cx)
                .aria_description(detail)
                .pl(px(CHILD_PADDING));
            Tooltip::new(name, trigger, detail).render(t, window, cx)
        };
    let complete = branch
        .completed
        .map(|(name, detail)| file(name, "Updated", detail, Icon::CheckCircle, t.chart[2]));
    let current = stack().children(
        branch
            .review
            .iter()
            .map(|&(name, detail)| file(name, "Updated", detail, Icon::GitDiff, t.blue())),
    );
    let waiting = stack()
        .child(file(
            "Receipt",
            "← Payment form",
            "Waiting for Payment form",
            Icon::Clock,
            t.chart[4],
        ))
        .child(file(
            "Order emails",
            "← Receipt",
            "Waiting for Receipt",
            Icon::Clock,
            t.chart[4],
        ));
    let body = stack().gap(px(8.)).when_some(complete, |s, completed| {
        s.child(section(
            g,
            "Iteration 1",
            "Complete",
            branch.review.is_empty(),
            completed,
            cx,
        ))
    });
    if branch.review.is_empty() {
        return body.when(branch.completed.is_none(), |s| {
            s.child(meta("No changes to review", t).p_2())
        });
    }
    body.child(section(
        g,
        "Iteration 2",
        "Awaiting approval",
        true,
        current,
        cx,
    ))
    .child(section(g, "Waiting to refresh", "2", true, waiting, cx))
}

fn choice(
    name: &'static str,
    item: Item,
    selected: Option<&str>,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    item.render_selectable(name, selected == Some(name), t)
        .debug_selector(move || format!("select-{name}"))
        .on_click(cx.listener(move |g, _, _, cx| select(g, name, cx)))
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn changes_show_current_and_waiting_files_in_one_line(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, CHANGES.name);
    assert!(cx.debug_bounds("select-Checkout").is_none());
    for selector in [
        "select-Payment form",
        "select-Cart drawer",
        "select-Receipt",
        "select-Order emails",
    ] {
        assert_eq!(cx.debug_bounds(selector).unwrap().size.height, px(22.));
    }
    let receipt = cx.debug_bounds("select-Receipt").unwrap();
    cx.simulate_mouse_move(receipt.center(), None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("tooltip").is_some());
    click(cx, "select-Receipt");
    assert_eq!(cx.debug_bounds("select-Receipt"), Some(receipt));
    click(cx, "group-Iteration 1");
    assert_eq!(
        cx.debug_bounds("select-Checkout").unwrap().size.height,
        px(22.)
    );
    click(cx, "group-Iteration 2");
    assert!(cx.debug_bounds("select-Payment form").is_none());
    assert!(cx.debug_bounds("select-Receipt").is_some());
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn entries_select_without_expanding_or_showing_a_branch_picker(cx: &mut gpui::TestAppContext) {
    for (story, first, second, name) in [
        (
            "Plan",
            "select-Save a cart",
            "select-Guest checkout",
            "Save a cart",
        ),
        (
            "Changes",
            "select-Payment form",
            "select-Cart drawer",
            "Payment form",
        ),
    ] {
        let (gallery, cx) = crate::tests::focus_story(cx, story);
        let before = cx.debug_bounds(second).unwrap();
        click(cx, first);
        assert_eq!(cx.debug_bounds(second), Some(before));
        assert!(cx.debug_bounds("branch-picker").is_none());
        gallery.update(cx, |g, cx| {
            assert_eq!(selection(g, cx), Some(name));
        });
    }
}
