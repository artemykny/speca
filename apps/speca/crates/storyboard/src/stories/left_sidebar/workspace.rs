use std::collections::HashSet;

use components::{Icon, Theme, Tree, TreeItem};
use gpui::{Context, Div, ScrollHandle, Stateful, Window, prelude::*};

#[cfg(all(test, debug_assertions))]
use gpui::px;

use super::{Gallery, SelectFile};

pub(in crate::stories) const ENTRIES: &[&str] = &[
    "Product/",
    "Product/Cart",
    "Product/Checkout",
    "Product/Checkout/Guest checkout",
    "Product/Checkout/Delivery options",
    "Product/Checkout/Payment rules",
    "Product/Checkout/Delivery area",
    "Product/Orders",
    "Product/Emails/",
    "Product/Emails/Order emails",
    "Product/Emails/Refunds",
    "Design/",
    "Design/Cart drawer",
    "Design/Payment form",
    "Design/Payment form/Card selector",
    "Design/Payment form/Billing address",
    "Design/Payment form/Order total",
    "Design/Payment form/Inline errors",
    "Design/Payment form/Payment progress",
    "Design/Receipt",
    "Entity types/",
    "Entity types/Component",
    "Entity types/Design rule",
    "Entity types/Feature",
    "Entity types/Screen",
    "Entity types/Specification",
    "brief.md",
];

pub(in crate::stories) fn file_name(path: &'static str) -> &'static str {
    path.trim_end_matches('/').rsplit('/').next().unwrap()
}

pub(super) fn file_icon(path: &str, t: Theme) -> (Icon, gpui::Hsla) {
    if path.ends_with('/') {
        (Icon::Folder, t.chart[1])
    } else if path.starts_with("Product/Checkout/") || path.starts_with("Design/Payment form/") {
        (Icon::FileText, t.muted_foreground)
    } else if path.starts_with("Product/") {
        (Icon::Box, t.chart[2])
    } else if path.starts_with("Design/") {
        (Icon::Layers, t.chart[3])
    } else if path.starts_with("Entity types/") {
        (Icon::Type, t.chart[2])
    } else {
        (Icon::FileText, t.muted_foreground)
    }
}

pub(super) fn is_descendant(path: &str, ancestor: &str) -> bool {
    path.trim_end_matches('/')
        .strip_prefix(ancestor.trim_end_matches('/'))
        .is_some_and(|rest| rest.starts_with('/'))
}

fn has_children(path: &str) -> bool {
    ENTRIES.iter().any(|entry| is_descendant(entry, path))
}

struct Explorer {
    collapsed: HashSet<&'static str>,
    scroll: ScrollHandle,
}

impl Default for Explorer {
    fn default() -> Self {
        Self {
            collapsed: HashSet::from([
                "Product/Checkout",
                "Product/Emails/",
                "Design/Payment form",
                "Entity types/",
            ]),
            scroll: ScrollHandle::new(),
        }
    }
}

impl Explorer {
    fn rows(&self, selected: Option<&str>) -> impl Iterator<Item = Row> {
        ENTRIES
            .iter()
            .copied()
            .filter(|&path| {
                !self
                    .collapsed
                    .iter()
                    .any(|parent| is_descendant(path, parent))
            })
            .map(move |path| {
                let expanded = has_children(path).then(|| !self.collapsed.contains(path));
                let active = selected.is_some_and(|file| {
                    file == path || (expanded == Some(false) && is_descendant(file, path))
                });
                Row {
                    path,
                    expanded,
                    active,
                }
            })
    }
}

fn toggle(g: &mut Gallery, path: &'static str, all: bool, cx: &mut Context<Gallery>) {
    let expanded = g.story.state::<Explorer>(cx).update(cx, |state, _| {
        let collapsed = &mut state.collapsed;
        let expand = collapsed.contains(path);
        if all {
            if expand {
                collapsed.clear();
            } else {
                collapsed.extend(ENTRIES.iter().copied().filter(|entry| has_children(entry)));
            }
        } else if expand {
            collapsed.remove(path);
        } else {
            collapsed.insert(path);
        }
        expand
    });
    let verb = if expanded { "Expanded" } else { "Collapsed" };
    let target = if all { "all folders" } else { file_name(path) };
    g.story.log(format!("{verb} {target}"));
    cx.notify();
}

pub(super) fn tree(
    g: &Gallery,
    selected: Option<&str>,
    select: SelectFile,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let state = g.story.state::<Explorer>(cx);
    let explorer = state.read(cx);
    let items = explorer
        .rows(selected)
        .map(|row| row.item(g.theme, select, cx));
    Tree::new("files", &explorer.scroll, items)
        .render(g.theme, window, cx)
        .flex_1()
}

struct Row {
    path: &'static str,
    expanded: Option<bool>,
    active: bool,
}

impl Row {
    fn item(self, t: Theme, select: SelectFile, cx: &Context<Gallery>) -> TreeItem {
        let Self {
            path,
            expanded,
            active,
        } = self;
        let folder = path.ends_with('/');
        let depth = path.trim_end_matches('/').matches('/').count();
        let (icon, tint) = file_icon(path, t);
        let mut item = TreeItem::new(path, file_name(path), depth)
            .selected(active)
            .icon(icon, if active && !folder { t.blue() } else { tint });
        if let Some(open) = expanded {
            item = item.branch(
                open,
                cx.listener(move |g, modifiers: &gpui::Modifiers, _, cx| {
                    toggle(g, path, modifiers.alt, cx);
                }),
            );
        }
        if folder {
            return item;
        }
        item.text_color(t.foreground.blend(t.muted_foreground.opacity(0.2)))
            .on_activate(cx.listener(move |g, modifiers: &gpui::Modifiers, _, cx| {
                if expanded.is_some() && modifiers.alt {
                    toggle(g, path, true, cx);
                } else {
                    select(g, path, cx);
                }
            }))
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn workspace_shows_active_branches_above_the_unfiltered_tree(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, super::WORKSPACE.name);
    assert!(cx.debug_bounds("filter-files").is_none());
    let branches = cx.debug_bounds("active-branches").unwrap();
    assert!(cx.debug_bounds("branch-picker").is_none());
    let first = cx.debug_bounds("tree-item-branch-guest-checkout").unwrap();
    let review = cx
        .debug_bounds("tree-item-update-guest-checkout-Payment form")
        .unwrap();
    let product = cx.debug_bounds("tree-item-Product/").unwrap();
    assert_eq!(first.size.height, product.size.height);
    assert_eq!(review.size.height, product.size.height);
    assert!(cx.debug_bounds("tree-item-branch-main").is_none());
    let cart = cx.debug_bounds("tree-item-Product/Cart").unwrap();
    let panel = cx.debug_bounds("sidebar-navigation").unwrap();
    let branch_heading = cx.debug_bounds("heading-Active branches").unwrap();
    let file_heading = cx.debug_bounds("heading-Files").unwrap();
    assert_eq!(branch_heading.top(), panel.top());
    assert_eq!(branches.top(), branch_heading.bottom());
    assert!(file_heading.top() >= branches.bottom());
    assert_eq!(product.top(), file_heading.bottom() + px(4.));
    assert_eq!(product.size.width, panel.size.width);
    assert_eq!(product.size.height, px(22.));
    assert_eq!(cart.top(), product.bottom());
    let alt = gpui::Modifiers {
        alt: true,
        ..Default::default()
    };
    cx.simulate_click(
        gpui::point(product.left() + px(1.), product.center().y),
        alt,
    );
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    assert!(cx.debug_bounds("tree-item-Design/Payment form").is_none());
    cx.simulate_click(product.center(), alt);
    assert!(
        cx.debug_bounds("tree-item-Product/Emails/Refunds")
            .is_some()
    );
    assert!(
        cx.debug_bounds("tree-item-Product/Checkout/Payment rules")
            .is_some()
    );
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn checkout_opens_and_expands_independently(cx: &mut gpui::TestAppContext) {
    use super::click;

    let (gallery, cx) = crate::tests::focus_story(cx, super::WORKSPACE.name);
    let child = "tree-item-Product/Checkout/Guest checkout";
    let disclosure = "disclosure-Product/Checkout";
    assert!(cx.debug_bounds(child).is_none());
    click(cx, disclosure);
    assert!(cx.debug_bounds(child).is_some());
    gallery.update(cx, |g, cx| assert_eq!(super::selection(g, cx), None));
    click(cx, "tree-item-Product/Checkout");
    gallery.update(cx, |g, cx| {
        assert_eq!(super::selection(g, cx), Some("Product/Checkout"))
    });
    click(cx, child);
    click(cx, disclosure);
    assert!(cx.debug_bounds(child).is_none());
    gallery.update(cx, |g, cx| {
        let selected = super::selection(g, cx);
        assert_eq!(selected, Some("Product/Checkout/Guest checkout"));
        let explorer = g.story.state::<Explorer>(cx);
        assert!(
            explorer
                .read(cx)
                .rows(selected)
                .any(|row| row.path == "Product/Checkout" && row.active)
        );
    });
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn arrows_navigate_visible_rows_and_enter_selects_a_file(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, super::WORKSPACE.name);
    let folder = cx.debug_bounds("tree-item-Product/").unwrap();
    cx.simulate_click(folder.center(), gpui::Modifiers::none());
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    cx.simulate_keystrokes("right right down enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    gallery.update(cx, |g, cx| {
        assert_eq!(super::selection(g, cx), Some("Product/Checkout"));
    });
    cx.simulate_keystrokes("left left");
    assert!(cx.debug_bounds("tree-item-Product/Cart").is_none());
    assert!(cx.debug_bounds("tree-item-Design/Payment form").is_some());
}
