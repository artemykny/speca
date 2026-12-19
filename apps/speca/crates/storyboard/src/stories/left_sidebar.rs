use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{Icon, Sidebar, SidebarCollapse, SidebarGroup, SidebarItem};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

pub(super) const PRODUCT_ENTITIES: &[&str] = &["Cart", "Checkout", "Orders"];
const BRANCH: &str = "guest-checkout";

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
    "Browse product and design entities in Storefront.",
    |g, window, cx| {
        let groups = [
            Group("Product", Icon::FileText, PRODUCT_ENTITIES),
            Group(
                "Design",
                Icon::Grid,
                &["Cart drawer", "Payment form", "Receipt"],
            ),
        ];
        sidebar(g, window, cx, &groups)
    },
)
.group("Sidebar");

pub(super) const PLAN: Story = Story::page(
    Section::Patterns,
    "Plan",
    Icon::Pencil,
    "Select a current or archived plan for this branch.",
    |g, window, cx| {
        let groups = [
            Group(
                "In progress",
                Icon::Pencil,
                &["Guest checkout", "Save a cart"],
            ),
            Group(
                "Archived",
                Icon::CheckCircle,
                &["Order emails", "Cart totals"],
            ),
        ];
        sidebar(g, window, cx, &groups)
    },
)
.group("Sidebar");

pub(super) const CHANGES: Story = Story::page(
    Section::Patterns,
    "Changes",
    Icon::GitDiff,
    "See which entities are ready for review and which are waiting.",
    |g, window, cx| {
        let groups = [
            Group(
                "Ready for review",
                Icon::GitDiff,
                &["Payment form", "Cart drawer"],
            ),
            Group(
                "Waiting for dependencies",
                Icon::Clock,
                &["Receipt", "Order emails"],
            ),
        ];
        sidebar(g, window, cx, &groups)
    },
)
.group("Sidebar");

pub(super) const VERSION_CONTROL: Story = Story::page(
    Section::Patterns,
    "Version control",
    Icon::Branch,
    "Browse branches and recent commits in Storefront.",
    |g, window, cx| {
        let groups = [
            Group("Branches", Icon::Branch, &[BRANCH, "main"]),
            Group(
                "History",
                Icon::Clock,
                &["Allow guest orders", "Show cart totals", "Add receipts"],
            ),
        ];
        sidebar(g, window, cx, &groups)
    },
)
.group("Sidebar");

struct Group(&'static str, Icon, &'static [&'static str]);

fn sidebar(
    g: &Gallery,
    window: &mut Window,
    cx: &mut Context<Gallery>,
    groups: &[Group],
) -> AnyElement {
    let t = g.theme;
    let name = g.story.definition.name;
    let title = div()
        .px(px(12.))
        .pt(px(8.))
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .truncate()
        .child(name);
    let project = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .p(px(10.))
        .child(Icon::Box.render(20., t.muted_foreground))
        .child(
            div()
                .min_w_0()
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
                        .child(BRANCH),
                ),
        );
    let mut sidebar = Sidebar::new(name, false)
        .collapsible(SidebarCollapse::None)
        .header(title)
        .footer(project)
        .on_select(cx.listener(|g, id: &usize, _, cx| {
            g.story.set("item", *id);
            cx.notify();
        }));
    let selected = g.story.value("item");
    let mut offset = 0;
    for &Group(label, icon, names) in groups {
        let items = names.iter().enumerate().map(|(i, &name)| {
            let id = offset + i;
            SidebarItem::new(id, name, icon).active(selected == id)
        });
        sidebar = sidebar.group(SidebarGroup::new(label, items));
        offset += names.len();
    }
    sidebar
        .render(t, window, cx)
        .debug_selector(move || format!("sidebar-{name}"))
        .into_any_element()
}
