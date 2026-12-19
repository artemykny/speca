mod version_control;
mod workspace;

pub(super) use workspace::{ENTRIES, file_icon, file_name};

use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{Icon, Theme, Tooltip};
use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, Hsla, Role, SharedString, Stateful, Window,
    div, prelude::*, px,
};

pub(super) const PRODUCT_ENTITIES: &[&str] = &["Cart", "Checkout", "Orders"];

const ROW_PADDING: f32 = 6.;
pub(super) const CHILD_PADDING: f32 = ROW_PADDING + 8.;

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

pub(super) const VERSION_CONTROL: Story = Story::page(
    Section::Patterns,
    "Version control",
    Icon::Branch,
    "Stage files, commit changes and browse commit history.",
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
    let selected = selection(g, cx).or(Some("Product/Cart"));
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
        panel.child(workspace::tree(g, file, on_select, window, cx))
    } else {
        let selected = selection(g, cx);
        let body = match name {
            "Plan" => plans(g, selected.or(Some("Guest checkout")), cx),
            "Changes" => changes(g, selected.or(Some("Payment form")), window, cx),
            "Version control" => version_control::content(g, window, cx),
            _ => unreachable!(),
        };
        panel
            .text_size(px(13.))
            .line_height(px(18.))
            .overflow_y_scroll()
            .px(px(6.))
            .py(px(5.))
            .child(body)
    };
    div()
        .size_full()
        .debug_selector(move || format!("sidebar-{name}"))
        .child(panel)
        .into_any_element()
}

fn blue(t: Theme) -> Hsla {
    if t.dark { t.chart[1] } else { t.ring }
}

fn selection_bg(t: Theme) -> Hsla {
    t.sidebar
        .blend(blue(t).opacity(if t.dark { 0.27 } else { 0.14 }))
}

pub(super) fn stack() -> Div {
    div().flex().flex_col().flex_none().min_w_0().gap(px(1.))
}

pub(super) fn row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    t: Theme,
) -> Stateful<Div> {
    let accent = blue(t);
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.into())
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .flex_none()
        .items_center()
        .min_w_0()
        .h(px(26.))
        .px(px(ROW_PADDING))
        .gap(px(6.))
        .rounded(px(Theme::RADIUS_SM))
        .when_else(
            selected,
            |s| {
                s.aria_selected(true).bg(selection_bg(t)).text_color(
                    t.foreground
                        .blend(accent.opacity(if t.dark { 0.25 } else { 0.55 })),
                )
            },
            |s| s.hover(|s| s.bg(t.secondary.opacity(0.75))),
        )
        .active(|s| s.bg(accent.opacity(if t.dark { 0.32 } else { 0.19 })))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(1.).spread_radius(px(1.)).inset()]))
}

pub(super) fn title(text: impl Into<SharedString>) -> Div {
    div().flex_1().min_w_0().truncate().child(text.into())
}

pub(super) fn meta(text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_size(px(11.5))
        .line_height(px(15.))
        .text_color(t.muted_foreground)
        .child(text.into())
}

fn lines(label: impl Into<SharedString>, detail: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .child(div().truncate().child(label.into()))
        .child(meta(detail, t))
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
    let caret = if expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    row(label, label, false, t)
        .debug_selector(move || format!("group-{label}"))
        .aria_expanded(expanded)
        .h(px(25.))
        .gap(px(4.))
        .text_size(px(12.))
        .text_color(t.muted_foreground)
        .child(caret.render(14., t.muted_foreground))
        .child(
            div()
                .flex_none()
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
        .child(meta(summary, t).flex_1().text_right().text_size(px(11.)))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.story.set(label, (!expanded).into());
            g.story.log(format!(
                "{} {label}",
                if expanded { "Collapsed" } else { "Expanded" }
            ));
            cx.notify();
        }))
}

#[cfg(all(test, debug_assertions))]
pub(super) fn click(cx: &mut gpui::VisualTestContext, selector: &'static str) {
    let target = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_click(target, gpui::Modifiers::none());
}

fn plans(g: &Gallery, selected: Option<&str>, cx: &Context<Gallery>) -> Div {
    let t = g.theme;
    let item = |name: &'static str, detail, icon: Icon, color| {
        choice(name, detail, selected, t, cx)
            .pl(px(CHILD_PADDING))
            .h(px(40.))
            .child(icon.render(15., color))
            .child(lines(name, detail, t))
    };
    let active = stack()
        .child(item(
            "Save a cart",
            "2 open questions",
            Icon::ChatCircle,
            t.chart[4],
        ))
        .child(item(
            "Guest checkout",
            "Ready for review",
            Icon::FileText,
            blue(t),
        ));
    let draft = item(
        "Delivery estimates",
        "Cart and Checkout",
        Icon::Pencil,
        t.muted_foreground,
    );
    let archived = stack().children(
        [("Cart totals", "Dec 18"), ("Email receipts", "Dec 16")]
            .into_iter()
            .map(|(name, date)| {
                choice(name, date, selected, t, cx)
                    .pl(px(CHILD_PADDING))
                    .child(Icon::CheckCircle.render(15., t.chart[2]))
                    .child(title(name))
                    .child(meta(date, t).flex_none())
            }),
    );
    stack()
        .gap(px(8.))
        .child(
            choice("New plan", "Start a plan", selected, t, cx)
                .child(Icon::Plus.render(15., blue(t)))
                .child(title("New plan")),
        )
        .child(section(g, "Needs input", "2", true, active, cx))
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
    let mut file =
        |name: &'static str, status: &'static str, detail: &'static str, icon: Icon, color| {
            let trigger = choice(name, detail, selected, t, cx)
                .w_full()
                .pl(px(CHILD_PADDING))
                .h(px(22.))
                .child(icon.render(15., color))
                .child(title(name))
                .child(meta(status, t).flex_none());
            Tooltip::new(name, trigger, detail).render(t, window, cx)
        };
    let completed = file(
        "Checkout",
        "Updated",
        "Guest orders approved",
        Icon::CheckCircle,
        t.chart[2],
    );
    let current = stack()
        .child(file(
            "Payment form",
            "Updated",
            "Guest payment fields",
            Icon::GitDiff,
            blue(t),
        ))
        .child(file(
            "Cart drawer",
            "Updated",
            "Guest checkout link",
            Icon::GitDiff,
            blue(t),
        ));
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
    stack()
        .gap(px(8.))
        .child(section(g, "Iteration 1", "Complete", false, completed, cx))
        .child(section(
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
    detail: &'static str,
    selected: Option<&str>,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    row(name, name, selected == Some(name), t)
        .debug_selector(move || format!("select-{name}"))
        .aria_description(detail)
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
