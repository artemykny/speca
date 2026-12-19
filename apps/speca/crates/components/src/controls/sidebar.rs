use gpui::{
    AnyElement, App, BoxShadow, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window,
    div, prelude::*, px,
};
use std::rc::Rc;

use super::{Listener, interactive};
use crate::{Button, ButtonSize, ButtonVariant, Icon, OverlaySide, Placement, Theme, Tooltip};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidebarSide {
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidebarVariant {
    Default,
    Floating,
    Inset,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidebarCollapse {
    Offcanvas,
    Icon,
    None,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidebarItemSize {
    Small,
    Default,
    Large,
}

pub struct SidebarItem {
    id: usize,
    title: SharedString,
    icon: Icon,
    active: bool,
    disabled: bool,
    outline: bool,
    size: SidebarItemSize,
    badge: Option<SharedString>,
    action: Option<AnyElement>,
    children: Vec<SidebarItem>,
}

impl SidebarItem {
    pub fn new(id: usize, title: impl Into<SharedString>, icon: Icon) -> Self {
        Self {
            id,
            title: title.into(),
            icon,
            active: false,
            disabled: false,
            outline: false,
            size: SidebarItemSize::Default,
            badge: None,
            action: None,
            children: Vec::new(),
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn outline(mut self, outline: bool) -> Self {
        self.outline = outline;
        self
    }

    pub fn size(mut self, size: SidebarItemSize) -> Self {
        self.size = size;
        self
    }

    pub fn badge(mut self, value: impl Into<SharedString>) -> Self {
        self.badge = Some(value.into());
        self
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.action = Some(element.into_any_element());
        self
    }

    pub fn children(mut self, items: impl IntoIterator<Item = SidebarItem>) -> Self {
        self.children = items.into_iter().collect();
        self
    }
}

pub struct SidebarGroup {
    label: SharedString,
    action: Option<AnyElement>,
    items: Vec<SidebarItem>,
}

impl SidebarGroup {
    pub fn new(
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = SidebarItem>,
    ) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().collect(),
            action: None,
        }
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.action = Some(element.into_any_element());
        self
    }
}

pub struct Sidebar {
    id: ElementId,
    collapsed: bool,
    side: SidebarSide,
    variant: SidebarVariant,
    collapse: SidebarCollapse,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    groups: Vec<SidebarGroup>,
    content: Option<(SharedString, AnyElement)>,
    toggle: Option<Rc<Listener<bool>>>,
    select: Option<Rc<Listener<usize>>>,
}

impl Sidebar {
    pub fn new(id: impl Into<ElementId>, collapsed: bool) -> Self {
        Self {
            id: id.into(),
            collapsed,
            side: SidebarSide::Left,
            variant: SidebarVariant::Default,
            collapse: SidebarCollapse::Offcanvas,
            header: None,
            footer: None,
            groups: Vec::new(),
            content: None,
            toggle: None,
            select: None,
        }
    }

    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn collapsible(mut self, mode: SidebarCollapse) -> Self {
        self.collapse = mode;
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn group(mut self, group: SidebarGroup) -> Self {
        self.groups.push(group);
        self
    }

    pub fn content(mut self, title: impl Into<SharedString>, body: impl IntoElement) -> Self {
        self.content = Some((title.into(), body.into_any_element()));
        self
    }

    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.toggle = Some(Rc::new(handler));
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(handler));
        self
    }

    fn item(
        &self,
        item: SidebarItem,
        nested: bool,
        theme: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let compact = self.collapsed && self.collapse == SidebarCollapse::Icon;
        let height = if compact {
            32.
        } else if nested {
            28.
        } else {
            match item.size {
                SidebarItemSize::Small => 28.,
                SidebarItemSize::Default => 36.,
                SidebarItemSize::Large => 48.,
            }
        };
        let id = item.id;
        let small = item.size == SidebarItemSize::Small;
        let button = interactive(id.into(), Role::Button, theme, item.disabled)
            .aria_label(item.title.clone())
            .aria_selected(item.active)
            .h(px(height))
            .gap(px(10.))
            .rounded(px(Theme::RADIUS_LG))
            .overflow_hidden()
            .when_else(
                compact,
                |s| s.w(px(32.)).justify_center(),
                |s| {
                    s.pl(px(if nested { 12. } else { 10. }))
                        .pr_3()
                        .flex_1()
                        .min_w_0()
                },
            )
            .when(item.outline, |s| {
                s.shadow(vec![
                    BoxShadow::new(px(0.), px(0.), theme.border).spread_radius(px(1.)),
                ])
                .bg(theme.background)
            })
            .when(item.active, |s| {
                s.bg(theme.accent)
                    .when(!nested, |s| s.font_weight(FontWeight::MEDIUM))
            })
            .when(!item.disabled, |s| {
                s.hover(|s| {
                    let s = s.bg(theme.accent);
                    if item.outline {
                        s.shadow(vec![
                            BoxShadow::new(px(0.), px(0.), theme.accent).spread_radius(px(1.)),
                        ])
                    } else {
                        s
                    }
                })
                .active(|s| s.bg(theme.accent))
                .focus_visible(|s| {
                    let surface = if item.active {
                        theme.accent
                    } else if item.outline {
                        theme.background
                    } else {
                        theme.sidebar
                    };
                    s.bg(surface).shadow(vec![theme.focus_ring(1.)])
                })
                .when_some(self.select.clone(), |s, handler| {
                    s.on_click(move |_, w, cx| handler(&id, w, cx))
                })
            })
            .child(item.icon.render(16., theme.foreground))
            .when(!compact, |s| {
                s.text_size(px(if small { 12. } else { 14. }))
                    .line_height(px(if small { 16. } else { 20. }))
                    .child(div().truncate().flex_1().child(item.title.clone()))
                    .when_some(item.badge, |s, badge| {
                        s.child(
                            div()
                                .min_w(px(20.))
                                .text_center()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(badge),
                        )
                    })
            });
        let button = if compact && !item.disabled {
            let side = if self.side == SidebarSide::Left {
                OverlaySide::Right
            } else {
                OverlaySide::Left
            };
            Tooltip::new((self.id.clone(), id.to_string()), button, item.title)
                .placement(Placement::new(side))
                .render(theme, window, cx)
        } else {
            button
        };
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(button)
                    .when(!compact, |s| s.children(item.action)),
            )
            .when(!compact && !item.children.is_empty(), |s| {
                s.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .mx(px(14.))
                        .px(px(10.))
                        .py(px(2.))
                        .border_l_1()
                        .border_color(theme.border)
                        .children(
                            item.children
                                .into_iter()
                                .map(|child| self.item(child, true, theme, window, cx)),
                        ),
                )
            })
    }

    pub fn render(mut self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let left = self.side == SidebarSide::Left;
        let can_toggle = self.collapse != SidebarCollapse::None;
        let floating = can_toggle && self.variant == SidebarVariant::Floating;
        let inset = can_toggle && self.variant == SidebarVariant::Inset;
        let compact = self.collapsed && self.collapse == SidebarCollapse::Icon;
        let hidden = self.collapsed && self.collapse == SidebarCollapse::Offcanvas;
        let groups = std::mem::take(&mut self.groups)
            .into_iter()
            .enumerate()
            .map(|(index, group)| {
                div()
                    .id(index)
                    .role(Role::Group)
                    .aria_label(group.label.clone())
                    .flex()
                    .flex_col()
                    .flex_none()
                    .p_2()
                    .when(!compact && !group.label.is_empty(), |s| {
                        s.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .px_3()
                                .h(px(32.))
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.muted_foreground)
                                .child(div().min_w_0().truncate().child(group.label))
                                .children(group.action),
                        )
                    })
                    .child(
                        div().flex().flex_col().gap(px(2.)).children(
                            group
                                .items
                                .into_iter()
                                .map(|item| self.item(item, false, theme, window, cx)),
                        ),
                    )
            });
        let content = div()
            .id("groups")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .overflow_y_scroll()
            .children(groups);
        let width = if compact {
            48.
        } else if floating || inset {
            240.
        } else {
            256.
        };
        let nav = div()
            .id("navigation")
            .debug_selector(|| "sidebar-navigation".into())
            .role(Role::Navigation)
            .flex()
            .flex_col()
            .bg(theme.sidebar)
            .when_else(
                self.content.is_none() && !compact,
                |s| s.flex_1().min_w_0(),
                |s| s.flex_none().w(px(width)),
            )
            .border_color(theme.border)
            .when(floating || inset, |s| s.m_2())
            .when(floating, |s| {
                s.rounded(px(Theme::RADIUS_2XL)).shadow_sm().child(
                    div()
                        .absolute()
                        .inset(px(-1.))
                        .rounded(px(Theme::RADIUS_2XL + 1.))
                        .border_1()
                        .border_color(theme.border),
                )
            })
            .when(can_toggle && !floating && !inset, |s| {
                s.when_else(left, |s| s.border_r_1(), |s| s.border_l_1())
            })
            .when_some(self.header, |s, h| {
                s.child(div().p_2().when(!compact, |s| s.child(h)))
            })
            .child(content)
            .when_some(self.footer, |s, f| {
                s.child(div().p_2().when(!compact, |s| s.child(f)))
            });
        let collapsed = self.collapsed;
        let toggle = self.toggle.clone();
        let body = self.content.map(|(title, child)| {
            div()
                .id("main")
                .role(Role::Main)
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .bg(theme.background)
                .when(inset, |s| {
                    s.m_2()
                        .rounded(px(Theme::RADIUS_2XL))
                        .shadow_sm()
                        .when(!self.collapsed, |s| {
                            s.when_else(left, |s| s.ml_0(), |s| s.mr_0())
                        })
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .p_4()
                        .border_b_1()
                        .border_color(theme.border)
                        .when(can_toggle, |s| {
                            s.child(
                                Button::new("sidebar-toggle", "Toggle sidebar")
                                    .size(ButtonSize::IconSmall)
                                    .variant(ButtonVariant::Ghost)
                                    .icon(Icon::Sidebar)
                                    .on_click(move |_, w, cx| {
                                        if let Some(toggle) = &toggle {
                                            toggle(&!collapsed, w, cx)
                                        }
                                    })
                                    .render(theme)
                                    .aria_expanded(!collapsed),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(16.))
                                .line_height(px(24.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(title),
                        ),
                )
                .child(
                    div()
                        .id("content")
                        .min_h_0()
                        .flex_1()
                        .overflow_y_scroll()
                        .child(child),
                )
        });
        // Like SidebarProvider, listen throughout this window while the sidebar
        // is mounted. A key handler on the panel misses focus in sibling views.
        if can_toggle && let Some(toggle) = self.toggle {
            let shortcut = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
                let owner = window.window_handle();
                let state = cx.weak_entity();
                let subscription = cx.intercept_keystrokes(move |event, w, cx| {
                    let key = &event.keystroke;
                    if w.window_handle() == owner
                        && key.key == "b"
                        && (key.modifiers.platform || key.modifiers.control)
                        && let Some(state) = state.upgrade()
                    {
                        let Shortcut {
                            collapsed, toggle, ..
                        } = state.read(cx);
                        toggle.clone()(&!*collapsed, w, cx);
                        cx.stop_propagation();
                    }
                });
                Shortcut {
                    _subscription: subscription,
                    collapsed,
                    toggle: toggle.clone(),
                }
            });
            shortcut.update(cx, |state, _| {
                state.toggle = toggle;
                state.collapsed = collapsed;
            });
        }
        let mut layout = div()
            .id(self.id)
            .flex()
            .size_full()
            .text_color(theme.foreground)
            .when(inset, |s| s.bg(theme.sidebar));
        if hidden {
            layout = layout.children(body);
        } else if left {
            layout = layout.child(nav).children(body);
        } else {
            layout = layout.children(body).child(nav);
        }
        layout
    }
}

struct Shortcut {
    _subscription: gpui::Subscription,
    collapsed: bool,
    toggle: Rc<Listener<bool>>,
}
