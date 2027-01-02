use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, Bounds, Div, ElementId, Entity, FocusHandle, FontWeight, KeyDownEvent, MouseButton,
    Pixels, Point, Role, ScrollHandle, SharedString, Stateful, Window, anchored, canvas,
    container_query, deferred, div, prelude::*, px,
};

use super::{
    Listener, destructive_fill, interactive,
    popover::{expanded_trigger, option_row},
};
use crate::{Icon, OverlayAlign, OverlaySide, Placement, Popover, Theme, UiText};

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantArray, strum::VariantNames)]
pub enum DropdownMenuSize {
    Default,
    Small,
}

enum Kind {
    Action(usize),
    Submenu(Vec<MenuItem>),
    Label,
    Separator,
}

pub struct MenuItem {
    title: SharedString,
    kind: Kind,
    disabled: bool,
    destructive: bool,
    inset: bool,
    icon: Option<Icon>,
    shortcut: Option<SharedString>,
    checked: Option<bool>,
    radio: bool,
}

impl MenuItem {
    pub fn new(id: usize, title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            kind: Kind::Action(id),
            disabled: false,
            destructive: false,
            inset: false,
            icon: None,
            shortcut: None,
            checked: None,
            radio: false,
        }
    }

    pub fn submenu(title: impl Into<SharedString>, items: impl IntoIterator<Item = Self>) -> Self {
        Self {
            kind: Kind::Submenu(items.into_iter().collect()),
            ..Self::new(0, title)
        }
    }

    pub fn label(title: impl Into<SharedString>) -> Self {
        Self {
            kind: Kind::Label,
            ..Self::new(0, title)
        }
    }

    pub fn separator() -> Self {
        Self {
            kind: Kind::Separator,
            ..Self::new(0, "")
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn radio(mut self, selected: bool) -> Self {
        self.checked = Some(selected);
        self.radio = true;
        self
    }

    fn selectable(&self) -> bool {
        !self.disabled && matches!(self.kind, Kind::Action(_) | Kind::Submenu(_))
    }

    fn children(&self) -> Option<&[MenuItem]> {
        match &self.kind {
            Kind::Submenu(items) => Some(items),
            _ => None,
        }
    }

    fn row(&self, index: usize, selected: bool, menu: &Menu, theme: Theme) -> Stateful<Div> {
        let navigation = menu.mode == Mode::Navigation;
        let menubar = menu.mode == Mode::Bar;
        match self.kind {
            Kind::Separator => {
                return div()
                    .id(index)
                    .role(Role::Splitter)
                    .h_px()
                    .bg(theme.border)
                    .my_1();
            }
            Kind::Label => {
                return div()
                    .id(index)
                    .role(Role::Label)
                    .meta_text()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.muted_foreground)
                    .px_2()
                    .py_1()
                    .when(self.inset, |s| s.pl(px(28.)))
                    .child(self.title.clone());
            }
            _ => {}
        }
        let role = if self.radio {
            Role::MenuItemRadio
        } else if self.checked.is_some() {
            Role::MenuItemCheckBox
        } else if navigation {
            Role::Link
        } else {
            Role::MenuItem
        };
        let color = if self.destructive {
            theme.destructive
        } else {
            theme.foreground
        };
        let active = if self.destructive {
            destructive_fill(theme)
        } else {
            theme.accent
        };
        option_row(index, menu.size == DropdownMenuSize::Small)
            .role(role)
            .aria_label(self.title.clone())
            .aria_selected(selected)
            .relative()
            .when(self.inset, |s| s.pl(px(28.)))
            .text_color(color)
            .when_else(
                self.disabled,
                |s| s.opacity(0.5),
                |s| s.hover(|s| s.bg(active)),
            )
            .when(selected, |s| s.bg(active))
            .when_some(self.icon, |s, icon| s.child(icon.render(16., color)))
            .child(div().flex_grow_1().min_w_0().child(self.title.clone()))
            .when_some(self.shortcut.clone(), |s, key| {
                s.child(
                    div()
                        .meta_text()
                        .text_color(if selected {
                            color
                        } else {
                            theme.muted_foreground
                        })
                        .child(key),
                )
            })
            .when_some(self.checked, |s, checked| {
                s.aria_toggled(checked.into())
                    .when_else(menubar, |s| s.pl_7().pr(px(6.)), |s| s.pr_8())
                    .when(checked, |s| {
                        s.child(Icon::CheckRegular.render(16., color).absolute().when_else(
                            menubar,
                            |s| s.left(px(6.)),
                            |s| s.right_2(),
                        ))
                    })
            })
            .when(self.children().is_some(), |s| {
                s.child(Icon::ChevronRight.render(16., color))
            })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Dropdown,
    Context,
    Bar,
    Navigation,
}

/// The root points to the trigger. Each subsequent index selects a row in one popup.
#[derive(Default)]
struct Cursor {
    root: Option<usize>,
    rows: Vec<usize>,
    // Each open panel scrolls independently, including a root with no highlighted row.
    scroll: Vec<ScrollHandle>,
    position: Option<Point<Pixels>>,
}

fn step(items: &[MenuItem], from: Option<usize>, reverse: bool) -> Option<usize> {
    let len = items.len();
    let start =
        from.filter(|&i| i < len)
            .map_or(if reverse { len.saturating_sub(1) } else { 0 }, |i| {
                if reverse {
                    (i + len - 1) % len
                } else {
                    (i + 1) % len
                }
            });
    (0..len)
        .map(|offset| {
            if reverse {
                (start + len - offset) % len
            } else {
                (start + offset) % len
            }
        })
        .find(|&index| items[index].selectable())
}

impl Cursor {
    fn show(&mut self, root: usize) {
        self.root = Some(root);
        self.rows.clear();
        self.scroll = vec![ScrollHandle::new()];
    }

    fn open(&mut self, root: usize, items: &[MenuItem], reverse: bool) {
        self.show(root);
        self.rows.extend(step(items, None, reverse));
    }

    fn select(&mut self, depth: usize, index: usize, item: &MenuItem) {
        self.highlight(depth, index);
        if let Some(children) = item.children() {
            // Keep a level open even if it has no enabled rows.
            self.rows
                .push(step(children, None, false).unwrap_or(children.len()));
            self.scroll.push(ScrollHandle::new());
        }
    }

    fn highlight(&mut self, depth: usize, index: usize) {
        self.rows.truncate(depth);
        self.scroll.truncate(depth + 1);
        self.rows.push(index);
    }

    fn tab_link(&mut self, items: &[MenuItem], reverse: bool) -> bool {
        let current = self.rows.pop();
        if reverse {
            let Some(current) = current else {
                return false;
            };
            // Shift-Tab from the first link returns to the trigger.
            self.rows
                .extend(items.iter().take(current).rposition(MenuItem::selectable));
        } else {
            let start = current.map_or(0, |i| i + 1);
            let Some(next) = (start..items.len()).find(|&index| items[index].selectable()) else {
                return false;
            };
            self.rows.push(next);
        }
        true
    }

    fn close(&mut self) {
        *self = Self::default();
    }
}

#[derive(Default)]
struct Geometry {
    triggers: Vec<Bounds<Pixels>>,
    panels: Vec<Bounds<Pixels>>,
}

#[derive(Default)]
struct MenuState {
    pinned: bool,
    cursor: Cursor,
    handles: Vec<FocusHandle>,
    geometry: Rc<RefCell<Geometry>>,
    hover: Option<gpui::Task<()>>,
}

impl MenuState {
    fn schedule_navigation(&mut self, open: Option<usize>, cx: &mut gpui::Context<Self>) {
        self.hover = Some(cx.spawn(async move |entity, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(150))
                .await;
            let _ = entity.update(cx, |state, cx| {
                state.cursor.close();
                if let Some(root) = open {
                    state.cursor.show(root);
                }
                cx.notify();
            });
        }));
    }
}

struct Menu {
    mode: Mode,
    size: DropdownMenuSize,
    placement: Placement,
    roots: Vec<MenuItem>,
    listener: Option<Rc<Listener<usize>>>,
    state: Entity<MenuState>,
}

impl Menu {
    fn items(&self, cursor: &Cursor, depth: usize) -> Option<&[MenuItem]> {
        let mut current = self.roots.get(cursor.root?)?;
        for &index in cursor.rows.get(..depth)? {
            current = current.children()?.get(index)?;
        }
        current.children()
    }

    fn activate(&self, depth: Option<usize>, index: usize, window: &mut Window, cx: &mut App) {
        let cursor = &self.state.read(cx).cursor;
        let items = match depth {
            None => &self.roots[..],
            Some(level) => self.items(cursor, level).unwrap_or_default(),
        };
        let Some(item) = items.get(index).filter(|item| item.selectable()) else {
            return;
        };
        self.state.update(cx, |state, cx| {
            state.hover = None;
            match &item.kind {
                Kind::Action(_) if item.checked.is_some() && depth.is_some() => {}
                Kind::Action(_) => state.cursor.close(),
                Kind::Submenu(children) => match depth {
                    Some(level) => state.cursor.select(level, index, item),
                    None if state.cursor.root == Some(index) => state.cursor.close(),
                    None if !window.last_input_was_keyboard() || self.mode == Mode::Navigation => {
                        state.cursor.show(index)
                    }
                    None => state.cursor.open(index, children, false),
                },
                _ => return,
            }
            cx.notify();
        });
        if let Kind::Action(id) = item.kind
            && let Some(listener) = self.listener.as_ref()
        {
            listener(&id, window, cx);
        }
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let key = event.keystroke.key.as_str();
        if self.mode == Mode::Navigation {
            self.state.update(cx, |state, _| state.hover = None);
        }
        let data = self.state.read(cx);
        let cursor = &data.cursor;
        let Some(root) = cursor
            .root
            .or_else(|| data.handles.iter().position(|f| f.is_focused(window)))
        else {
            return;
        };
        let Some(trigger) = self.roots.get(root).filter(|r| r.selectable()) else {
            return;
        };
        let open = cursor.root.is_some();
        let depth = cursor.rows.len().saturating_sub(1);
        let items = self.items(cursor, depth).unwrap_or_default();
        let selected = cursor.rows.last().copied();
        let submenu = selected
            .and_then(|i| items.get(i))
            .and_then(MenuItem::children)
            .is_some();
        match key {
            "tab" if open => {
                let keep_open = self.state.update(cx, |state, cx| {
                    let keep_open = self.mode == Mode::Navigation
                        && state
                            .cursor
                            .tab_link(items, event.keystroke.modifiers.shift);
                    if !keep_open {
                        state.cursor.close();
                    }
                    cx.notify();
                    keep_open
                });
                if !keep_open {
                    return;
                }
            }
            "escape" | "left" if depth > 0 => {
                self.state.update(cx, |state, cx| {
                    state.cursor.rows.pop();
                    state.cursor.scroll.pop();
                    cx.notify();
                });
            }
            "escape" if open => {
                self.state.update(cx, |state, cx| {
                    state.cursor.close();
                    cx.notify();
                });
            }
            "enter" | "space" | "right" if open && (key != "right" || submenu) => {
                if let Some(index) = selected {
                    self.activate(Some(depth), index, window, cx);
                } else if self.mode == Mode::Navigation {
                    self.activate(None, root, window, cx);
                }
            }
            "left" | "right" if matches!(self.mode, Mode::Bar | Mode::Navigation) => {
                if let Some(index) = step(&self.roots, Some(root), key == "left") {
                    self.state.update(cx, |state, cx| {
                        state.handles[index].focus(window, cx);
                        if open {
                            if let Some(items) = self.roots[index].children() {
                                state.cursor.open(index, items, false);
                            } else {
                                state.cursor.close();
                            }
                        }
                        cx.notify();
                    });
                }
            }
            "up" | "down" | "home" | "end" if self.mode == Mode::Navigation => {
                if !open && key == "down" && trigger.children().is_some() {
                    self.state.update(cx, |state, cx| {
                        state.cursor.show(root);
                        cx.notify();
                    });
                }
            }
            "up" | "down" | "home" | "end" if open => {
                let from = if matches!(key, "home" | "end") {
                    None
                } else {
                    selected
                };
                if let Some(index) = step(items, from, matches!(key, "up" | "end")) {
                    self.state.update(cx, |state, cx| {
                        state.cursor.highlight(depth, index);
                        cx.notify();
                    });
                }
            }
            "f10" if self.mode == Mode::Context && event.keystroke.modifiers.shift => {
                self.state.update(cx, |state, cx| {
                    state.cursor.position = None;
                    state
                        .cursor
                        .open(root, trigger.children().unwrap_or_default(), false);
                    cx.notify();
                });
            }
            "up" | "down" if self.mode != Mode::Context && trigger.children().is_some() => {
                self.state.update(cx, |state, cx| {
                    state
                        .cursor
                        .open(root, trigger.children().unwrap_or_default(), key == "up");
                    cx.notify();
                });
            }
            _ if open
                && self.mode != Mode::Navigation
                && !event.keystroke.modifiers.platform
                && !event.keystroke.modifiers.control =>
            {
                let Some(text) = event
                    .keystroke
                    .key_char
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                else {
                    return;
                };
                let prefix = text.to_lowercase();
                let start = selected.map_or(0, |index| index + 1);
                let Some(index) = (0..items.len())
                    .map(|offset| (start + offset) % items.len())
                    .find(|&index| {
                        items[index].selectable()
                            && items[index].title.to_lowercase().starts_with(&prefix)
                    })
                else {
                    return;
                };
                self.state.update(cx, |state, cx| {
                    state.cursor.highlight(depth, index);
                    cx.notify();
                });
            }
            _ => return,
        }
        let cursor = &self.state.read(cx).cursor;
        if let Some(&row) = cursor.rows.last()
            && let Some(scroll) = cursor.scroll.last()
        {
            scroll.scroll_to_item(row);
        }
        window.prevent_default();
        cx.stop_propagation();
    }

    fn trigger(
        self: &Rc<Self>,
        index: usize,
        custom: Option<Stateful<Div>>,
        theme: Theme,
        cx: &App,
    ) -> Stateful<Div> {
        let data = self.state.read(cx);
        let item = &self.roots[index];
        let navigation = self.mode == Mode::Navigation;
        let expanded = data.cursor.root == Some(index);
        let has_popup = item.children().is_some();
        let trigger = custom.unwrap_or_else(|| {
            interactive(
                index.into(),
                if navigation {
                    Role::Link
                } else {
                    Role::MenuItem
                },
                theme,
                item.disabled,
            )
            .debug_selector(|| format!("menu-trigger-{index}"))
            .h(px(if navigation {
                Theme::SMALL_CONTROL_HEIGHT
            } else {
                24.
            }))
            .px(px(if navigation { 8. } else { 6. }))
            .rounded(px(Theme::RADIUS_SM))
            .gap_1()
            .ui_text()
            .text_color(theme.foreground)
            .font_weight(FontWeight::MEDIUM)
            .when(!item.disabled, |s| s.hover(|s| s.bg(theme.muted)))
            .when(navigation, |s| s.focus(|s| s.bg(theme.muted)))
            .when(self.mode == Mode::Bar, |s| {
                s.focus_visible(|s| s.bg(theme.accent))
            })
            .when(expanded || item.checked == Some(true), |s| {
                s.bg(theme.muted.opacity(if navigation { 0.5 } else { 1. }))
            })
            .child(item.title.clone())
            .when(navigation && has_popup, |s| {
                s.child(
                    if expanded {
                        Icon::ChevronUp
                    } else {
                        Icon::ChevronDown
                    }
                    .render(12., theme.foreground)
                    .relative()
                    .top_px(),
                )
            })
        });
        if item.disabled {
            return trigger;
        }
        let trigger = trigger
            .track_focus(&data.handles[index])
            .when(self.mode == Mode::Dropdown, |s| s.flex_grow_1())
            .when(has_popup, |s| s.aria_expanded(expanded))
            .when(
                expanded && (!navigation || !data.cursor.rows.is_empty()),
                |s| s.focus_visible(|s| s).focus(|s| s),
            )
            .when(expanded && self.mode == Mode::Dropdown, |s| {
                expanded_trigger(s, theme)
            });
        if data.pinned {
            return trigger;
        }
        let menu = self.clone();
        if self.mode == Mode::Context {
            let close = self.state.clone();
            return trigger
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    if close.read(cx).cursor.root.is_some() {
                        close.update(cx, |state, cx| {
                            state.cursor.close();
                            cx.notify();
                        });
                    }
                })
                .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                    menu.state.update(cx, |state, cx| {
                        state.handles[index].focus(window, cx);
                        state.cursor.position = Some(event.position);
                        state.cursor.show(index);
                        cx.notify();
                    });
                    cx.stop_propagation();
                });
        }
        let open_on_press = matches!(self.mode, Mode::Bar | Mode::Dropdown) && has_popup;
        trigger
            .when(open_on_press, |s| {
                let menu = self.clone();
                s.on_mouse_down(MouseButton::Left, move |_, w, cx| {
                    menu.activate(None, index, w, cx)
                })
            })
            .on_click(move |event, w, cx| {
                if !open_on_press || !matches!(event, gpui::ClickEvent::Mouse(_)) {
                    menu.activate(None, index, w, cx);
                }
            })
            .when(matches!(self.mode, Mode::Bar | Mode::Navigation), |s| {
                let menu = self.clone();
                s.on_hover(move |hover, window, cx| {
                    if window.last_input_was_keyboard() {
                        return;
                    }
                    if menu.roots[index].children().is_none() {
                        return;
                    }
                    menu.state.update(cx, |state, cx| {
                        if navigation {
                            state.hover = None;
                            if !*hover {
                                state.schedule_navigation(None, cx);
                            } else if state.cursor.root != Some(index) {
                                state.schedule_navigation(Some(index), cx);
                            }
                        } else if *hover
                            && state.cursor.root.is_some()
                            && state.cursor.root != Some(index)
                        {
                            state.handles[index].focus(window, cx);
                            state.cursor.show(index);
                            cx.notify();
                        }
                    });
                })
            })
    }

    fn panel(
        self: &Rc<Self>,
        depth: usize,
        items: &[MenuItem],
        target: Bounds<Pixels>,
        theme: Theme,
        window: &Window,
        cx: &App,
    ) -> Div {
        let data = self.state.read(cx);
        // Pointer opens only highlight the hovered row and open submenu ancestors.
        let active = data.cursor.rows.get(depth).copied().filter(|_| {
            (!data.pinned && window.last_input_was_keyboard()) || depth + 1 < data.cursor.rows.len()
        });
        let navigation = self.mode == Mode::Navigation;
        let bounds = data.geometry.clone();
        let height = window.viewport_size().height;
        let max_height =
            if depth == 0 && self.mode != Mode::Context && !self.placement.side.horizontal() {
                target.top().max(height - target.bottom()) - px(self.placement.offset)
            } else {
                height - px(16.)
            };
        let popup = Popover::surface(theme)
            .id(("menu", depth))
            .debug_selector(|| format!("menu-{depth}"))
            .role(Role::Menu)
            .when(navigation && !data.pinned, |s| {
                let state = self.state.clone();
                s.on_hover(move |hover, window, cx| {
                    if window.last_input_was_keyboard() {
                        return;
                    }
                    state.update(cx, |state, cx| {
                        if *hover {
                            state.hover = None;
                        } else {
                            state.schedule_navigation(None, cx);
                        }
                    });
                })
            })
            .map(|s| match (self.mode, depth) {
                (Mode::Navigation, _) => s.w(px(192.)),
                (Mode::Dropdown, 0) if data.pinned => s.min_w(px(128.)).w_full(),
                (Mode::Dropdown, 0) if self.size == DropdownMenuSize::Small => {
                    s.min_w(target.size.width.max(px(128.)))
                }
                (Mode::Dropdown, 0) | (Mode::Bar, 0) => {
                    let minimum = if self.mode == Mode::Bar { 144. } else { 128. };
                    s.w(target.size.width.max(px(minimum)))
                }
                (Mode::Context, _) => s.min_w(px(144.)),
                (Mode::Bar, _) => s.min_w(px(128.)),
                (Mode::Dropdown, _) => s.min_w(px(96.)),
            })
            .p_1()
            .flex()
            .flex_col()
            .max_h(max_height.max(px(0.)))
            .track_scroll(&data.cursor.scroll[depth])
            .overflow_y_scroll()
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .children(items.iter().enumerate().map(|(index, item)| {
                item.row(index, active == Some(index), self, theme)
                    .debug_selector(move || format!("menu-{depth}-row-{index}"))
                    .when(!data.pinned && item.selectable(), |s| {
                        let menu = self.clone();
                        let click = self.clone();
                        s.on_hover(move |over, _, cx| {
                            if *over {
                                menu.state.update(cx, |state, cx| {
                                    if let Some(item) = menu
                                        .items(&state.cursor, depth)
                                        .and_then(|list| list.get(index))
                                    {
                                        state.cursor.select(depth, index, item);
                                        cx.notify();
                                    }
                                });
                            }
                        })
                        .on_click(move |_, w, cx| click.activate(Some(depth), index, w, cx))
                    })
            }));
        div().child(popup).child(
            canvas(
                move |rect, _, _| {
                    let mut geometry = bounds.borrow_mut();
                    geometry.panels.resize(depth + 1, Bounds::default());
                    geometry.panels[depth] = rect;
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
    }
}

pub struct DropdownMenu {
    id: ElementId,
    size: DropdownMenuSize,
    trigger: Option<Stateful<Div>>,
    pinned: bool,
    pub(super) trigger_focus: Option<FocusHandle>,
    items: Vec<MenuItem>,
    on_select: Option<Rc<Listener<usize>>>,
    placement: Placement,
}

impl DropdownMenu {
    pub fn new(
        id: impl Into<ElementId>,
        trigger: Stateful<Div>,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        let mut menu = Self::bar(id, [MenuItem::submenu("", items)]);
        menu.trigger = Some(trigger);
        menu
    }

    pub(super) fn bar(id: impl Into<ElementId>, items: impl IntoIterator<Item = MenuItem>) -> Self {
        Self {
            id: id.into(),
            size: DropdownMenuSize::Default,
            trigger: None,
            pinned: false,
            trigger_focus: None,
            items: items.into_iter().collect(),
            on_select: None,
            placement: Placement {
                align: OverlayAlign::Start,
                ..Placement::new(OverlaySide::Bottom)
            },
        }
    }

    pub fn size(mut self, size: DropdownMenuSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_select(mut self, listener: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(listener));
        self
    }

    /// Keep the first menu and its first submenu visible in the layout.
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.render_mode(Mode::Dropdown, theme, window, cx)
    }

    pub(super) fn render_mode(
        mut self,
        mode: Mode,
        theme: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| MenuState::default());
        state.update(cx, |state, cx| {
            if self.pinned != state.pinned {
                state.hover = None;
                state.cursor.close();
                state.pinned = self.pinned;
            }
            if self.pinned
                && let Some(items) = self.items.first().and_then(MenuItem::children)
            {
                let submenu = items.iter().position(|item| item.children().is_some());
                if state.cursor.root.is_none() || submenu != state.cursor.rows.first().copied() {
                    state.cursor.show(0);
                    if let Some(index) = submenu {
                        state.cursor.select(0, index, &items[index]);
                    }
                }
            }
            if let Some(handle) = self.trigger_focus {
                state.handles.clear();
                state.handles.push(handle);
            } else {
                state.handles.resize_with(self.items.len(), || {
                    cx.focus_handle().tab_index(0).tab_stop(true)
                });
            }
            if state
                .cursor
                .root
                .is_some_and(|root| !self.items.get(root).is_some_and(MenuItem::selectable))
            {
                state.cursor.close();
            }
        });
        let menu = Rc::new(Menu {
            mode,
            size: self.size,
            placement: self.placement,
            state,
            roots: self.items,
            listener: self.on_select,
        });
        let data = menu.state.read(cx);
        let open = data.cursor.root.is_some();
        let geometry = data.geometry.clone();
        let triggers = div()
            .flex()
            .items_center()
            .when(matches!(mode, Mode::Dropdown | Mode::Context), |s| {
                s.flex_grow_1().min_w_0()
            })
            .on_children_prepainted(move |bounds, window, _| {
                let mut geometry = geometry.borrow_mut();
                if open && !self.pinned && geometry.triggers != bounds {
                    window.on_next_frame(|window, _| window.refresh());
                }
                geometry.triggers = bounds;
            })
            .children(
                (0..menu.roots.len())
                    .map(|index| menu.trigger(index, self.trigger.take(), theme, cx)),
            );
        let keys = menu.clone();
        let mut container = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .when(mode == Mode::Bar, |s| {
                s.role(Role::MenuBar)
                    .h(px(Theme::CONTROL_HEIGHT))
                    .rounded(px(Theme::RADIUS_LG))
                    .p(px(3.))
                    .border_1()
                    .border_color(theme.border)
            })
            .when(mode == Mode::Navigation, |s| s.role(Role::Navigation))
            .when(!self.pinned, |s| {
                s.capture_key_down(move |event, w, cx| keys.key(event, w, cx))
            })
            .child(triggers);
        let Some(root) = data.cursor.root else {
            return container;
        };
        if self.pinned {
            let items = menu.items(&data.cursor, 0).unwrap_or_default();
            let mut panel = menu.panel(0, items, Bounds::default(), theme, window, cx);
            if let Some(&row) = data.cursor.rows.first() {
                let menu = menu.clone();
                // Wait for this panel's rows to be measured, still within the same frame.
                panel = panel.relative().child(
                    container_query(move |_, window, cx| {
                        let cursor = &menu.state.read(cx).cursor;
                        let scroll = &cursor.scroll[0];
                        let top = scroll.bounds_for_item(row).map_or(px(0.), |bounds| {
                            bounds.top() + scroll.offset().y - scroll.bounds().top() - px(3.)
                        });
                        let items = menu.items(cursor, 1).unwrap_or_default();
                        div().flex().pt(top).child(menu.panel(
                            1,
                            items,
                            Bounds::default(),
                            theme,
                            window,
                            cx,
                        ))
                    })
                    .absolute()
                    .left_full()
                    .top_0(),
                );
            }
            return div()
                .id(self.id)
                .flex()
                .flex_col()
                .when(mode != Mode::Dropdown, |s| s.items_start())
                .gap(px(self.placement.offset))
                .when(mode != Mode::Context, |s| s.child(container))
                .child(panel);
        }
        let geometry = data.geometry.borrow();
        let Some(mut target) = geometry.triggers.get(root).copied() else {
            return container;
        };
        let mut panels = 0;
        for depth in 0..data.cursor.rows.len().max(1) {
            let Some(items) = menu.items(&data.cursor, depth) else {
                break;
            };
            if depth > 0 {
                let scroll = &data.cursor.scroll[depth - 1];
                let Some(mut row) = scroll.bounds_for_item(data.cursor.rows[depth - 1]) else {
                    break;
                };
                row.origin += scroll.offset();
                target = row;
            }
            let anchor = if depth > 0 {
                Placement {
                    align: OverlayAlign::Start,
                    offset: 0.,
                    align_offset: if mode == Mode::Context { 4. } else { -3. },
                    ..Placement::new(OverlaySide::Right)
                }
                .anchor(target)
            } else if let Some(position) = data.cursor.position {
                anchored()
                    .position(position)
                    .offset(gpui::point(px(0.), px(4.)))
            } else {
                self.placement.anchor(target)
            };
            panels += 1;
            container = container.child(
                deferred(anchor.child(menu.panel(depth, items, target, theme, window, cx)))
                    .with_priority(depth + 2),
            );
        }
        let state = menu.state.clone();
        container.on_mouse_down_out(move |event, _, cx| {
            if !state
                .read(cx)
                .geometry
                .borrow()
                .panels
                .iter()
                .take(panels)
                .any(|p| p.contains(&event.position))
            {
                state.update(cx, |state, cx| {
                    state.cursor.close();
                    cx.notify();
                });
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_wrap_and_skip_unavailable_rows() {
        let items = [
            MenuItem::label("Actions"),
            MenuItem::new(1, "Open"),
            MenuItem::separator(),
            MenuItem::new(2, "Remove").disabled(true),
            MenuItem::new(3, "Duplicate"),
        ];
        assert_eq!(step(&items, None, false), Some(1));
        assert_eq!(step(&items, Some(1), false), Some(4));
        assert_eq!(step(&items, Some(4), false), Some(1));
        assert_eq!(step(&items, Some(1), true), Some(4));
        assert_eq!(step(&items[2..4], None, true), None);
        assert_eq!(step(&[], None, false), None);
    }

    #[test]
    fn selecting_a_sibling_closes_its_submenu() {
        let mut cursor = Cursor::default();
        let items = [
            MenuItem::submenu("Edit", [MenuItem::new(2, "Cut")]),
            MenuItem::new(1, "Open"),
        ];
        cursor.open(0, &items, false);
        cursor.select(0, 0, &items[0]);
        assert_eq!(cursor.rows, [0, 0]);
        cursor.select(0, 1, &items[1]);
        assert_eq!(cursor.rows, [1]);
    }
}
