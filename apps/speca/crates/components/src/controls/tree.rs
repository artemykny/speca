use std::rc::Rc;

use gpui::{
    App, Div, ElementId, FocusHandle, Hsla, Modifiers, Role, ScrollHandle, SharedString, Stateful,
    Window, div, prelude::*, px,
};

use super::Listener;
use crate::{Icon, Theme, UiText};

const CARET_SIZE: f32 = 15.;
const INDENT: f32 = 8.;

pub struct TreeItem {
    id: SharedString,
    label: SharedString,
    depth: usize,
    selected: bool,
    icon: Option<(Icon, Hsla)>,
    color: Option<Hsla>,
    branch: Option<(bool, Rc<Listener<Modifiers>>)>,
    activate: Option<Rc<Listener<Modifiers>>>,
}

impl TreeItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, depth: usize) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            depth,
            selected: false,
            icon: None,
            color: None,
            branch: None,
            activate: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn icon(mut self, icon: Icon, color: Hsla) -> Self {
        self.icon = Some((icon, color));
        self
    }

    pub fn text_color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// By default, activating a branch toggles it. An explicit action leaves the
    /// disclosure arrow and Left/Right available for independent expansion.
    pub fn branch(
        mut self,
        expanded: bool,
        toggle: impl Fn(&Modifiers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.branch = Some((expanded, Rc::new(toggle)));
        self
    }

    pub fn on_activate(
        mut self,
        action: impl Fn(&Modifiers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.activate = Some(Rc::new(action));
        self
    }

    fn render(&self, t: Theme, focus_visible: bool) -> Stateful<Div> {
        let left = 8. + self.depth as f32 * INDENT;
        let id = self.id.clone();
        let activate = self
            .activate
            .as_ref()
            .or_else(|| self.branch.as_ref().map(|(_, h)| h));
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
                self.selected,
                |s| s.bg(t.selection_fill()),
                |s| s.group_hover("tree-item", |s| s.bg(t.secondary.opacity(0.75))),
            )
            .group_active("tree-item", |s| s.bg(t.pressed_fill()))
            .when(focus_visible, |s| s.border_1().border_color(t.ring));
        let mut row = div()
            .id(id.clone())
            .group("tree-item")
            .debug_selector(move || format!("tree-item-{id}"))
            .role(Role::TreeItem)
            .aria_label(self.label.clone())
            .aria_level(self.depth + 1)
            .aria_selected(self.selected)
            .flex()
            .flex_none()
            .items_center()
            .h(px(22.))
            .min_w_0()
            .pl(px(left))
            .pr(px(7.))
            .gap(px(4.))
            .text_color(if self.selected {
                t.selection_text()
            } else {
                self.color.unwrap_or(t.foreground)
            })
            .child(highlight);
        if let Some((expanded, toggle)) = self.branch.clone() {
            let id = self.id.clone();
            let (caret, verb) = if expanded {
                (Icon::ChevronDown, "Collapse")
            } else {
                (Icon::ChevronRight, "Expand")
            };
            let disclosure = div()
                .id("disclosure")
                .debug_selector(move || format!("disclosure-{id}"))
                .role(Role::Button)
                .aria_label(format!("{verb} {}", self.label))
                .flex()
                .flex_none()
                .items_center()
                .h_full()
                .child(
                    caret
                        .render(CARET_SIZE, t.muted_foreground.opacity(0.8))
                        .group_hover("tree-item", |s| s.text_color(t.foreground)),
                )
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    toggle(&event.modifiers(), window, cx);
                });
            row = row.aria_expanded(expanded).child(disclosure);
        } else {
            row = row.child(div().flex_none().w(px(CARET_SIZE)));
        }
        row.when_some(self.icon, |s, (icon, tint)| s.child(icon.render(15., tint)))
            .child(div().min_w_0().truncate().child(self.label.clone()))
            .when_some(activate.cloned(), |s, action| {
                s.cursor_pointer().on_click(move |event, window, cx| {
                    action(&event.modifiers(), window, cx);
                })
            })
    }
}

pub struct Tree {
    id: ElementId,
    scroll: ScrollHandle,
    items: Vec<TreeItem>,
}

impl Tree {
    /// Pass visible rows in depth-first order, with stable IDs and roots at depth zero.
    pub fn new(
        id: impl Into<ElementId>,
        scroll: &ScrollHandle,
        items: impl IntoIterator<Item = TreeItem>,
    ) -> Self {
        Self {
            id: id.into(),
            scroll: scroll.clone(),
            items: items.into_iter().collect(),
        }
    }

    pub fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let handles: Vec<FocusHandle> = self
            .items
            .iter()
            .map(|item| {
                window
                    .use_keyed_state((self.id.clone(), item.id.clone()), cx, |_, cx| {
                        cx.focus_handle().tab_index(0)
                    })
                    .read(cx)
                    .clone()
            })
            .collect();
        let stop = handles
            .iter()
            .position(|handle| handle.is_focused(window))
            .or_else(|| self.items.iter().position(|item| item.selected))
            .unwrap_or(0);
        div()
            .id(self.id)
            .role(Role::Tree)
            .flex()
            .flex_col()
            .min_h_0()
            .py_1()
            .compact_text()
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .children(self.items.iter().enumerate().map(|(i, item)| {
                let focus_visible =
                    handles[i].is_focused(window) && window.last_input_was_keyboard();
                item.render(t, focus_visible)
                    .track_focus(&handles[i].clone().tab_stop(i == stop))
            }))
            .on_key_down(move |event, window, cx| {
                let Some(i) = handles.iter().position(|h| h.is_focused(window)) else {
                    return;
                };
                let item = &self.items[i];
                let next = match (event.keystroke.key.as_str(), &item.branch) {
                    ("up", _) => i.checked_sub(1),
                    ("down", _) => Some(i + 1),
                    ("home", _) => Some(0),
                    ("end", _) => Some(handles.len() - 1),
                    ("left", Some((true, toggle))) | ("right", Some((false, toggle))) => {
                        toggle(&event.keystroke.modifiers, window, cx);
                        None
                    }
                    ("left", _) => self.items[..i].iter().rposition(|r| r.depth < item.depth),
                    ("right", Some((true, _))) => self
                        .items
                        .get(i + 1)
                        .filter(|child| child.depth > item.depth)
                        .map(|_| i + 1),
                    _ => return,
                };
                if let Some(index) = next.filter(|&index| index < handles.len()) {
                    handles[index].focus(window, cx);
                    self.scroll.scroll_to_item(index);
                }
                cx.stop_propagation();
            })
    }
}
