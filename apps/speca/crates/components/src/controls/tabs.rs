use std::rc::Rc;

use gpui::{
    App, BoxShadow, Div, ElementId, FocusHandle, FontWeight, Role, Stateful, Window, black, div,
    prelude::*, px, transparent_black,
};

use super::{Listener, interactive};
use crate::{Orientation, Theme};

// Tabs and grouped toggles move focus independently of activation by Space or Enter.
pub(super) fn group_focus(
    item: Stateful<Div>,
    handles: &Rc<[FocusHandle]>,
    index: usize,
    tab_stop: bool,
    orientation: Orientation,
) -> Stateful<Div> {
    let handles = handles.clone();
    item.track_focus(&handles[index].clone().tab_stop(tab_stop))
        .on_key_down(move |event, window, cx| {
            let count = handles.len();
            let next = match (orientation, event.keystroke.key.as_str()) {
                (Orientation::Horizontal, "left") | (Orientation::Vertical, "up") => {
                    (index + count - 1) % count
                }
                (Orientation::Horizontal, "right") | (Orientation::Vertical, "down") => {
                    (index + 1) % count
                }
                (_, "home") => 0,
                (_, "end") => count - 1,
                _ => return,
            };
            handles[next].focus(window, cx);
            cx.stop_propagation();
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabsVariant {
    Default,
    Line,
}

pub struct Tabs {
    id: ElementId,
    labels: &'static [&'static str],
    selected: usize,
    variant: TabsVariant,
    on_select: Option<Rc<Listener<usize>>>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>, labels: &'static [&'static str], selected: usize) -> Self {
        Self {
            id: id.into(),
            labels,
            selected,
            variant: TabsVariant::Default,
            on_select: None,
        }
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        let line = self.variant == TabsVariant::Line;
        div()
            .id(self.id.clone())
            .role(Role::TabList)
            .flex()
            .items_center()
            .justify_center()
            .h(px(36.))
            .p(px(3.))
            .text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .when(!line, |s| s.rounded(px(Theme::RADIUS_XL)).bg(theme.muted))
            .child(TabTriggers(self, theme))
    }
}

#[derive(IntoElement)]
struct TabTriggers(Tabs, Theme);

impl RenderOnce for TabTriggers {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self(tabs, theme) = self;
        let line = tabs.variant == TabsVariant::Line;
        let count = tabs.labels.len();
        let handles = window.use_keyed_state(("tabs", count), cx, |_, cx| {
            (0..count)
                .map(|_| cx.focus_handle().tab_index(0))
                .collect::<Rc<[_]>>()
        });
        let handles = handles.read(cx);
        // Arrows move the tab stop too. Re-enter on the selected tab after leaving the list.
        let current = handles
            .iter()
            .position(|handle| handle.is_focused(window))
            .unwrap_or(tabs.selected);
        div()
            .flex()
            .when(line, |s| s.gap_1())
            .children(tabs.labels.iter().enumerate().map(|(index, &label)| {
                let selected = tabs.selected == index;
                interactive(index.into(), Role::Tab, theme, false)
                    .debug_selector(|| format!("tab-{index}"))
                    .map(|s| {
                        group_focus(s, handles, index, index == current, Orientation::Horizontal)
                    })
                    .aria_label(label)
                    .aria_selected(selected)
                    .relative()
                    .justify_center()
                    .h(px(29.))
                    .px(px(12.))
                    .rounded(px(Theme::RADIUS_LG))
                    .border_1()
                    .border_color(transparent_black())
                    .whitespace_nowrap()
                    .text_color(if selected && !theme.dark {
                        theme.foreground
                    } else {
                        theme.muted_foreground
                    })
                    .hover(|s| s.text_color(theme.foreground))
                    .focus_visible(|s| {
                        let surface = if line {
                            theme.background
                        } else if selected {
                            theme.popover
                        } else {
                            theme.muted
                        };
                        s.bg(surface)
                            .border_color(if line && selected && theme.dark {
                                surface
                            } else {
                                theme.ring
                            })
                            .shadow(vec![
                                theme.focus_ring(0.5),
                                theme.focus_ring(1.).spread_radius(px(1.)),
                            ])
                    })
                    .when(selected && !line, |s| {
                        s.bg(theme.popover).shadow(vec![
                            BoxShadow::new(px(0.), px(1.), black().opacity(0.05))
                                .blur_radius(px(1.)),
                        ])
                    })
                    .when_some(tabs.on_select.clone(), |s, listener| {
                        s.on_click(move |_, window, cx| listener(&index, window, cx))
                    })
                    .child(label)
                    .when(selected && line, |s| {
                        s.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom(px(-5.))
                                .h(px(2.))
                                .bg(theme.foreground),
                        )
                    })
            }))
    }
}
