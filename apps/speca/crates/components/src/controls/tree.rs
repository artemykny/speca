use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, Hsla, Modifiers, Role, ScrollHandle,
    SharedString, Stateful, Window, div, prelude::*, px,
};

use super::Listener;
use crate::{Button, ContextMenu, DropdownMenuSize, Icon, MenuItem, Theme, UiText};

const CARET_SIZE: f32 = 15.;
const INDENT: f32 = 8.;

pub struct TreeItem {
    id: SharedString,
    label: SharedString,
    detail: Option<SharedString>,
    depth: usize,
    selected: bool,
    full_row_highlight: bool,
    icon: Option<(Icon, Hsla)>,
    color: Option<Hsla>,
    branch: Option<(bool, Rc<Listener<Modifiers>>)>,
    activate: Option<Rc<Listener<Modifiers>>>,
    close: Option<Rc<Listener<Modifiers>>>,
    menu: Option<(Vec<MenuItem>, Rc<Listener<usize>>)>,
    editor: Option<AnyElement>,
}

impl TreeItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, depth: usize) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            depth,
            selected: false,
            full_row_highlight: false,
            icon: None,
            color: None,
            branch: None,
            activate: None,
            close: None,
            menu: None,
            editor: None,
        }
    }

    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Include the disclosure arrow and row padding in the highlight.
    pub fn full_row_highlight(mut self) -> Self {
        self.full_row_highlight = true;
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

    pub fn context_menu(
        mut self,
        items: Vec<MenuItem>,
        select: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = Some((items, Rc::new(select)));
        self
    }

    pub fn editor(mut self, content: impl IntoElement) -> Self {
        self.editor = Some(content.into_any_element());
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

    /// Show a close button and allow Delete or Backspace on the focused row.
    pub fn on_close(
        mut self,
        action: impl Fn(&Modifiers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some(Rc::new(action));
        self
    }

    /// Render a separately focusable row when the surrounding list owns scrolling.
    pub fn render_row(mut self, t: Theme) -> Stateful<Div> {
        self.render(t, false)
            .tab_index(0)
            .focus_visible(|s| s.shadow(vec![t.focus_ring(1.).spread_radius(px(1.)).inset()]))
            .when_some(self.branch, |row, (open, toggle)| {
                row.on_key_down(move |event, window, cx| {
                    if matches!(
                        (event.keystroke.key.as_str(), open),
                        ("left", true) | ("right", false)
                    ) {
                        toggle(&event.keystroke.modifiers, window, cx);
                        cx.stop_propagation();
                    }
                })
            })
    }

    fn render(&mut self, t: Theme, focus_visible: bool) -> Stateful<Div> {
        let left = 8. + self.depth as f32 * INDENT;
        let id = self.id.clone();
        let activate = self
            .activate
            .as_ref()
            .or_else(|| self.branch.as_ref().map(|(_, h)| h));
        let highlight = div()
            .id("highlight")
            .absolute()
            .inset_0()
            .when(!self.full_row_highlight, |s| {
                s.left(px(left + CARET_SIZE)).right_1()
            })
            .rounded(px(Theme::RADIUS_SM))
            .when_else(
                self.selected,
                |s| {
                    s.debug_selector(|| format!("tree-selection-{}", self.id))
                        .bg(t.selection_fill())
                },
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
        if let Some(editor) = self.editor.take() {
            return row.h_auto().py_1().child(editor);
        }
        let label = div()
            .debug_selector(|| format!("tree-label-{}", self.id))
            .min_w_0()
            .truncate()
            .child(self.label.clone());
        row.when_some(self.icon, |s, (icon, tint)| s.child(icon.render(15., tint)))
            .child(label)
            .when_some(self.detail.clone(), |s, text| {
                s.aria_description(text.clone()).child(
                    div()
                        .flex_none()
                        .ml_auto()
                        .when(self.close.is_none(), |s| s.pr(px(3.)))
                        .max_w(gpui::relative(0.48))
                        .truncate()
                        .compact_meta_text()
                        .text_color(t.muted_foreground)
                        .child(text),
                )
            })
            .when_some(self.close.clone(), |s, close| {
                let id = self.id.clone();
                s.child(
                    Button::icon_action(
                        "close",
                        format!("Close {}", self.label),
                        Icon::Close.render(12., t.muted_foreground),
                    )
                    .hover_bg(t.foreground.opacity(0.1))
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        close(&event.modifiers(), window, cx);
                    })
                    .render(t)
                    .tab_stop(false)
                    .size(px(18.))
                    .rounded(px(5.))
                    .when(self.detail.is_none(), |s| s.ml_auto())
                    .debug_selector(move || format!("tree-close-{id}")),
                )
            })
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
    headings: Vec<(usize, AnyElement)>,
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
            headings: Vec::new(),
        }
    }

    /// Sections share scrolling and keyboard navigation. Headings are never tab stops.
    pub fn section(
        mut self,
        heading: impl IntoElement,
        items: impl IntoIterator<Item = TreeItem>,
    ) -> Self {
        let start = self.items.len();
        self.items.extend(items);
        if self.items.len() > start {
            self.headings.push((start, heading.into_any_element()));
        }
        self
    }

    pub fn reveal_selected(&self) {
        if let Some(index) = self.items.iter().position(|item| item.selected) {
            self.scroll.scroll_to_item(index);
        }
    }

    pub fn render(mut self, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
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
        let mut headings = self.headings.into_iter().peekable();
        div()
            .id(self.id)
            .role(Role::Tree)
            .flex()
            .flex_col()
            .min_h_0()
            .when(headings.peek().is_none(), |s| s.py_1())
            .compact_text()
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .children(self.items.iter_mut().enumerate().map(|(i, item)| {
                let focus_visible =
                    handles[i].is_focused(window) && window.last_input_was_keyboard();
                let focus = handles[i].clone().tab_stop(i == stop);
                let row = item.render(t, focus_visible);
                let row = if let Some((items, select)) = item.menu.take() {
                    ContextMenu::new(("menu".into(), item.id.clone()), row.w_full(), items)
                        .focus_handle(&focus)
                        .size(DropdownMenuSize::Small)
                        .on_select(move |index, window, cx| select(index, window, cx))
                        .render(t, window, cx)
                        .flex_none()
                        .w_full()
                } else {
                    row.track_focus(&focus)
                };
                // Keep one scroll target per item, including the first row of each section.
                if let Some((_, heading)) = headings.next_if(|(index, _)| *index == i) {
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .child(heading)
                        .child(row)
                        .into_any_element()
                } else {
                    row.into_any_element()
                }
            }))
            .on_key_down(move |event, window, cx| {
                let Some(i) = handles.iter().position(|h| h.is_focused(window)) else {
                    return;
                };
                let item = &self.items[i];
                let next = match (event.keystroke.key.as_str(), &item.branch) {
                    ("delete" | "backspace", _) if !event.keystroke.modifiers.modified() => {
                        let Some(close) = &item.close else {
                            return;
                        };
                        if event.is_held {
                            return;
                        }
                        close(&event.keystroke.modifiers, window, cx);
                        i.checked_sub(1).or(Some(i + 1))
                    }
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
