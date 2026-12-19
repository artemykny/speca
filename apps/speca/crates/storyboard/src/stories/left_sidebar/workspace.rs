use std::collections::HashSet;

use components::{Icon, Theme};
use gpui::{
    Context, Div, FocusHandle, KeyDownEvent, Role, ScrollHandle, Stateful, Window, div, prelude::*,
    px,
};

use super::{Gallery, SelectFile};

const INDENT: f32 = 8.;
const CARET_SIZE: f32 = 15.;
const ROW_LEFT: f32 = 8.;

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

fn file_icon(path: &str, t: Theme) -> (Icon, gpui::Hsla) {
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

fn is_descendant(path: &str, ancestor: &str) -> bool {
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
    fn rows(&self, selected: Option<&str>) -> Vec<Row> {
        ENTRIES
            .iter()
            .copied()
            .filter(|&path| {
                !self
                    .collapsed
                    .iter()
                    .any(|parent| is_descendant(path, parent))
            })
            .map(|path| {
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
            .collect()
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
    let rows = explorer.rows(selected);
    let scroll = explorer.scroll.clone();
    let handles: Vec<FocusHandle> = rows
        .iter()
        .map(|row| {
            window
                .use_keyed_state(("workspace-row".into(), row.path), cx, |_, cx| {
                    cx.focus_handle().tab_index(0)
                })
                .read(cx)
                .clone()
        })
        .collect();
    let stop = handles
        .iter()
        .position(|handle| handle.is_focused(window))
        .or_else(|| rows.iter().position(|row| row.active))
        .unwrap_or(0);
    div()
        .id("files")
        .role(Role::Tree)
        .aria_label("Files")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .py_1()
        .text_size(px(13.))
        .line_height(px(18.))
        .track_scroll(&scroll)
        .overflow_y_scroll()
        .children(rows.iter().enumerate().map(|(i, row)| {
            let focus_visible = handles[i].is_focused(window) && window.last_input_was_keyboard();
            row.render(g.theme, focus_visible, select, cx)
                .track_focus(&handles[i].clone().tab_stop(i == stop))
        }))
        .on_key_down(cx.listener(move |g, event: &KeyDownEvent, window, cx| {
            let Some(i) = handles.iter().position(|h| h.is_focused(window)) else {
                return;
            };
            let row = &rows[i];
            let next = match (event.keystroke.key.as_str(), row.expanded) {
                ("up", _) => i.checked_sub(1),
                ("down", _) => Some(i + 1),
                ("home", _) => Some(0),
                ("end", _) => Some(rows.len() - 1),
                ("left", Some(true)) | ("right", Some(false)) => {
                    toggle(g, row.path, event.keystroke.modifiers.alt, cx);
                    None
                }
                ("left", _) => rows[..i]
                    .iter()
                    .rposition(|r| is_descendant(row.path, r.path)),
                ("right", Some(true)) => Some(i + 1),
                _ => return,
            };
            if let Some(index) = next.filter(|&index| index < handles.len()) {
                handles[index].focus(window, cx);
                scroll.scroll_to_item(index);
            }
            cx.stop_propagation();
        }))
}

struct Row {
    path: &'static str,
    expanded: Option<bool>,
    active: bool,
}

impl Row {
    fn render(
        &self,
        t: Theme,
        focus_visible: bool,
        select: SelectFile,
        cx: &Context<Gallery>,
    ) -> Stateful<Div> {
        let Self {
            path,
            expanded,
            active,
        } = *self;
        let name = file_name(path);
        let folder = path.ends_with('/');
        let depth = path.trim_end_matches('/').matches('/').count();
        let left = ROW_LEFT + depth as f32 * INDENT;
        let blue = if t.dark { t.chart[1] } else { t.ring };
        let (icon, icon_color) = file_icon(path, t);
        let label_color = if active {
            t.foreground
                .blend(blue.opacity(if t.dark { 0.25 } else { 0.55 }))
        } else if folder {
            t.foreground
        } else {
            t.foreground.blend(t.muted_foreground.opacity(0.2))
        };

        // Keep disclosure arrows outside the highlight but inside the hit area.
        let highlight = div()
            .id("highlight")
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(left + CARET_SIZE))
            .right_1()
            .rounded(px(Theme::RADIUS_SM))
            .when_else(
                active,
                |s| s.bg(blue.opacity(if t.dark { 0.27 } else { 0.14 })),
                |s| s.group_hover("workspace-row", |s| s.bg(t.secondary.opacity(0.75))),
            )
            .group_active("workspace-row", |s| {
                s.bg(blue.opacity(if t.dark { 0.32 } else { 0.19 }))
            })
            .when(focus_visible, |s| s.border_1().border_color(t.ring));
        div()
            .id(path)
            .group("workspace-row")
            .debug_selector(move || format!("file-{path}"))
            .role(Role::TreeItem)
            .aria_label(name)
            .aria_level(depth + 1)
            .aria_selected(active)
            .flex()
            .flex_none()
            .items_center()
            .cursor_pointer()
            .h(px(22.))
            .min_w_0()
            .pl(px(left))
            .pr(px(7.))
            .gap(px(4.))
            .text_color(label_color)
            .child(highlight)
            .when_some(expanded, |s, open| {
                let caret = if open {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                };
                let verb = if open { "Collapse" } else { "Expand" };
                let disclosure = div()
                    .id("disclosure")
                    .debug_selector(move || format!("disclosure-{path}"))
                    .role(Role::Button)
                    .aria_label(format!("{verb} {name}"))
                    .flex()
                    .flex_none()
                    .items_center()
                    .h_full()
                    .child(
                        caret
                            .render(CARET_SIZE, t.muted_foreground.opacity(0.8))
                            .group_hover("workspace-row", |s| s.text_color(t.foreground)),
                    )
                    .on_click(cx.listener(move |g, event: &gpui::ClickEvent, _, cx| {
                        cx.stop_propagation();
                        toggle(g, path, event.modifiers().alt, cx);
                    }));
                s.aria_expanded(open).child(disclosure)
            })
            .when(expanded.is_none(), |s| {
                s.child(div().flex_none().w(px(CARET_SIZE)))
            })
            .child(icon.render(15., if active && !folder { blue } else { icon_color }))
            .child(div().min_w_0().truncate().child(name))
            .on_click(cx.listener(move |g, event: &gpui::ClickEvent, _, cx| {
                if folder || (expanded.is_some() && event.modifiers().alt) {
                    toggle(g, path, event.modifiers().alt, cx);
                } else {
                    select(g, path, cx);
                }
            }))
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn workspace_shows_the_tree_without_filter_or_branch_picker(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, super::WORKSPACE.name);
    assert!(cx.debug_bounds("filter-files").is_none());
    assert!(cx.debug_bounds("branch-picker").is_none());
    let product = cx.debug_bounds("file-Product/").unwrap();
    let cart = cx.debug_bounds("file-Product/Cart").unwrap();
    let panel = cx.debug_bounds("sidebar-navigation").unwrap();
    assert_eq!(product.top(), panel.top() + px(4.));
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
    assert!(cx.debug_bounds("file-Product/Cart").is_none());
    assert!(cx.debug_bounds("file-Design/Payment form").is_none());
    cx.simulate_click(product.center(), alt);
    assert!(cx.debug_bounds("file-Product/Emails/Refunds").is_some());
    assert!(
        cx.debug_bounds("file-Product/Checkout/Payment rules")
            .is_some()
    );
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn checkout_opens_and_expands_independently(cx: &mut gpui::TestAppContext) {
    use super::click;

    let (gallery, cx) = crate::tests::focus_story(cx, super::WORKSPACE.name);
    let child = "file-Product/Checkout/Guest checkout";
    let disclosure = "disclosure-Product/Checkout";
    assert!(cx.debug_bounds(child).is_none());
    click(cx, disclosure);
    assert!(cx.debug_bounds(child).is_some());
    gallery.update(cx, |g, cx| assert_eq!(super::selection(g, cx), None));
    click(cx, "file-Product/Checkout");
    gallery.update(cx, |g, cx| {
        assert_eq!(super::selection(g, cx), Some("Product/Checkout"))
    });
    click(cx, child);
    click(cx, disclosure);
    assert!(cx.debug_bounds(child).is_none());
    gallery.update(cx, |g, cx| {
        let selected = super::selection(g, cx);
        assert_eq!(selected, Some("Product/Checkout/Guest checkout"));
        let rows = g.story.state::<Explorer>(cx).read(cx).rows(selected);
        assert!(
            rows.iter()
                .any(|row| row.path == "Product/Checkout" && row.active)
        );
    });
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn arrows_navigate_visible_rows_and_enter_selects_a_file(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, super::WORKSPACE.name);
    let folder = cx.debug_bounds("file-Product/").unwrap();
    cx.simulate_click(folder.center(), gpui::Modifiers::none());
    assert!(cx.debug_bounds("file-Product/Cart").is_none());
    cx.simulate_keystrokes("right right down enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    gallery.update(cx, |g, cx| {
        assert_eq!(super::selection(g, cx), Some("Product/Checkout"));
    });
    cx.simulate_keystrokes("left left");
    assert!(cx.debug_bounds("file-Product/Cart").is_none());
    assert!(cx.debug_bounds("file-Design/Payment form").is_some());
}
