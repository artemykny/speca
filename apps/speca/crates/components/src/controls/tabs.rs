use std::rc::Rc;

use gpui::{
    App, Div, ElementId, FocusHandle, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px, transparent_black,
};

use super::{Listener, interactive};
use crate::{Button, DropdownMenu, Icon, MenuItem, Orientation, Theme, UiText};

// Tabs and grouped toggles move focus independently of activation by Space or Enter.
pub(super) fn group_focus(
    item: Stateful<Div>,
    handles: &Rc<[FocusHandle]>,
    index: usize,
    tab_stop: bool,
    orientation: Orientation,
) -> Stateful<Div> {
    focus_with_selection(item, handles, index, tab_stop, orientation, None)
}

fn focus_with_selection(
    item: Stateful<Div>,
    handles: &Rc<[FocusHandle]>,
    index: usize,
    tab_stop: bool,
    orientation: Orientation,
    select: Option<Rc<Listener<usize>>>,
) -> Stateful<Div> {
    let handles = handles.clone();
    item.track_focus(&handles[index].clone().tab_stop(tab_stop))
        .on_key_down(move |event, window, cx| {
            let count = handles.len();
            let key = event.keystroke.key.as_str();
            // Document tabs activate as focus moves and stop at either end.
            if select.is_some()
                && ((key == "left" && index == 0) || (key == "right" && index + 1 == count))
            {
                return;
            }
            let next = match (orientation, key) {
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
            if let Some(select) = &select {
                select(&next, window, cx);
            }
            cx.stop_propagation();
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabsVariant {
    Default,
    Line,
}

const DOCUMENT_GAP: f32 = 3.;

enum Items {
    Labels(&'static [&'static str]),
    Documents(Documents),
}

struct Documents {
    entries: Vec<(SharedString, Icon)>,
    width: f32,
    picker: bool,
    on_close: Rc<Listener<usize>>,
}

pub struct Tabs {
    id: ElementId,
    items: Items,
    selected: usize,
    variant: TabsVariant,
    on_select: Option<Rc<Listener<usize>>>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>, labels: &'static [&'static str], selected: usize) -> Self {
        Self {
            id: id.into(),
            items: Items::Labels(labels),
            selected,
            variant: TabsVariant::Default,
            on_select: None,
        }
    }

    /// Closable tabs that switch to a picker when the available width runs out.
    pub fn documents(
        id: impl Into<ElementId>,
        entries: impl IntoIterator<Item = (SharedString, Icon)>,
        selected: usize,
        available: f32,
        on_close: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        const MIN_WIDTH: f32 = 108.;
        const MAX_WIDTH: f32 = 152.;
        let entries = entries.into_iter().collect::<Vec<_>>();
        let count = entries.len().max(1) as f32;
        let width = ((available + DOCUMENT_GAP) / count - DOCUMENT_GAP).floor();
        let picker = entries.len() > 1 && width < MIN_WIDTH;
        // The picker also needs room for a chevron and its gap.
        let width = if picker {
            available.floor().min(MAX_WIDTH + 19.)
        } else {
            width.min(MAX_WIDTH)
        };
        Self {
            items: Items::Documents(Documents {
                entries,
                width: width.max(24.),
                picker,
                on_close: Rc::new(on_close),
            }),
            ..Self::new(id, &[], selected)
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
        div()
            .id(self.id.clone())
            .role(Role::TabList)
            .flex()
            .items_center()
            .justify_center()
            .h(px(if matches!(self.items, Items::Documents(_)) {
                Theme::SMALL_CONTROL_HEIGHT
            } else {
                Theme::CONTROL_HEIGHT
            }))
            .ui_text()
            .font_weight(FontWeight::NORMAL)
            .child(TabTriggers(self, theme))
    }
}

#[derive(IntoElement)]
struct TabTriggers(Tabs, Theme);

impl RenderOnce for TabTriggers {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tabs = &self.0;
        let theme = self.1;
        let line = tabs.variant == TabsVariant::Line;
        let (count, docs) = match &tabs.items {
            Items::Labels(labels) => (labels.len(), None),
            Items::Documents(docs) => (docs.entries.len(), Some(docs)),
        };
        let handles = window.use_keyed_state(("tabs", count), cx, |_, cx| {
            (0..count)
                .map(|_| cx.focus_handle().tab_index(0))
                .collect::<Rc<[_]>>()
        });
        let handles = handles.read(cx).clone();
        // Arrows move the tab stop too. Re-enter on the selected tab after leaving the list.
        let current = handles
            .iter()
            .position(|handle| handle.is_focused(window))
            .unwrap_or(tabs.selected);
        let picker = docs.is_some_and(|d| d.picker);
        let mut list = div()
            .flex()
            .gap(px(if docs.is_some() { DOCUMENT_GAP } else { 2. }));
        for index in 0..count {
            let selected = tabs.selected == index;
            if picker && !selected {
                continue;
            }
            let color = if selected {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let id = match docs {
                Some(docs) => docs.entries[index].0.clone().into(),
                None => index.into(),
            };
            let trigger = interactive(
                id,
                if picker { Role::Button } else { Role::Tab },
                theme,
                false,
            )
            .relative()
            .h(px(Theme::SMALL_CONTROL_HEIGHT))
            .rounded(px(Theme::RADIUS_LG))
            .whitespace_nowrap()
            .text_color(color)
            .when(!picker, |s| {
                let activate = docs.and(tabs.on_select.clone());
                focus_with_selection(
                    s,
                    &handles,
                    index,
                    index == current,
                    Orientation::Horizontal,
                    activate,
                )
                .aria_selected(selected)
                .when_some(tabs.on_select.clone(), |s, listener| {
                    s.on_click(move |_, window, cx| listener(&index, window, cx))
                })
            });
            let item = match &tabs.items {
                Items::Documents(docs) => self.document(docs, index, trigger, color, window, cx),
                Items::Labels(labels) => trigger
                    .aria_label(labels[index])
                    .debug_selector(|| format!("tab-{index}"))
                    .justify_center()
                    .px(px(9.))
                    .border_1()
                    .border_color(transparent_black())
                    .when(selected && !line, |s| s.bg(theme.secondary))
                    .when(!selected, |s| {
                        s.hover(|s| s.text_color(theme.foreground).bg(theme.muted))
                    })
                    .focus_visible(|s| s.border_color(theme.ring).shadow(vec![]))
                    .child(labels[index])
                    .when(selected && line, |s| {
                        s.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom(px(-3.))
                                .h(px(2.))
                                .bg(theme.foreground),
                        )
                    }),
            };
            list = list.child(item);
        }
        list
    }
}

impl TabTriggers {
    fn document(
        &self,
        docs: &Documents,
        index: usize,
        trigger: Stateful<Div>,
        color: gpui::Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let tabs = &self.0;
        let theme = self.1;
        let selected = tabs.selected == index;
        let (label, icon) = &docs.entries[index];
        let trigger = trigger
            .aria_label(label.clone())
            .w(px(docs.width - 24.))
            .pl(px(7.))
            .gap(px(7.))
            .focus_visible(|s| s.shadow(vec![theme.focus_ring(0.5)]))
            .child(icon.render(15., color))
            .child(div().min_w_0().flex_1().truncate().child(label.clone()));
        let trigger = if docs.picker {
            let items = docs
                .entries
                .iter()
                .enumerate()
                .map(|(i, (label, _))| MenuItem::new(i, label.clone()));
            let trigger = trigger.child(Icon::ChevronDown.render(12., color));
            let mut menu = DropdownMenu::new("tab-picker", trigger, items);
            if let Some(select) = tabs.on_select.clone() {
                menu = menu.on_select(move |i, window, cx| select(i, window, cx));
            }
            menu.render(theme, window, cx)
        } else {
            trigger
        };
        let close = docs.on_close.clone();
        let close = Button::icon_action(
            "close",
            format!("Close {label}"),
            Icon::Close.render(12., theme.muted_foreground),
        )
        .hover_bg(theme.foreground.opacity(0.1))
        .on_click(move |_, window, cx| close(&index, window, cx))
        .render(theme)
        .size(px(20.))
        .rounded(px(5.))
        .debug_selector(|| format!("close-{label}"));
        div()
            .id(("tab", index))
            .debug_selector(|| format!("tab-{label}"))
            .flex()
            .items_center()
            .flex_none()
            .gap(px(2.))
            .w(px(docs.width))
            .rounded(px(Theme::RADIUS_LG))
            .when(selected, |s| s.bg(theme.secondary))
            .hover(|s| s.bg(theme.secondary))
            .child(trigger)
            .child(close)
    }
}
