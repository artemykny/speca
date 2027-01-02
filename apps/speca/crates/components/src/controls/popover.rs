use std::{cell::Cell, rc::Rc, time::Duration};

use crate::{Theme, UiText};
use gpui::{
    Anchor, Anchored, AnyElement, App, Bounds, Context, DispatchPhase, Div, ElementId, Entity,
    FocusHandle, FontWeight, MouseMoveEvent, Pixels, Role, SharedString, Stateful, Task, Window,
    anchored, canvas, deferred, div, point, prelude::*, px,
};

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum OverlaySide {
    Top,
    Right,
    Bottom,
    Left,
}

impl OverlaySide {
    pub(super) fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum OverlayAlign {
    Start,
    Center,
    End,
}

#[derive(Clone, Copy)]
pub struct Placement {
    pub side: OverlaySide,
    pub align: OverlayAlign,
    pub offset: f32,
    pub align_offset: f32,
}

impl Placement {
    pub const fn new(side: OverlaySide) -> Self {
        Self {
            side,
            align: OverlayAlign::Center,
            offset: 4.,
            align_offset: 0.,
        }
    }

    pub(super) fn anchor(self, target: Bounds<Pixels>) -> Anchored {
        use Anchor::*;
        use OverlayAlign::*;
        use OverlaySide::*;
        let (from, to) = match (self.side, self.align) {
            (Top, Start) => (TopLeft, BottomLeft),
            (Top, Center) => (TopCenter, BottomCenter),
            (Top, End) => (TopRight, BottomRight),
            (Right, Start) => (TopRight, TopLeft),
            (Right, Center) => (RightCenter, LeftCenter),
            (Right, End) => (BottomRight, BottomLeft),
            (Bottom, Start) => (BottomLeft, TopLeft),
            (Bottom, Center) => (BottomCenter, TopCenter),
            (Bottom, End) => (BottomRight, TopRight),
            (Left, Start) => (TopLeft, TopRight),
            (Left, Center) => (LeftCenter, RightCenter),
            (Left, End) => (BottomLeft, BottomRight),
        };
        let offset = px(self.offset);
        let align = px(self.align_offset);
        let delta = match self.side {
            Top => point(align, -offset),
            Right => point(offset, align),
            Bottom => point(align, offset),
            Left => point(-offset, align),
        };
        anchored()
            .attach(target, from)
            .anchor(to)
            .offset(delta)
            .snap_to_window_with_margin(px(8.))
    }
}

pub(super) fn option_row(index: usize, small: bool) -> Stateful<Div> {
    div()
        .id(index)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(if small { 4. } else { 6. }))
        .rounded(px(Theme::RADIUS_SM))
        .px_2()
        .py(px(if small { 2. } else { 4. }))
        .min_h(px(if small {
            24.
        } else {
            Theme::SMALL_CONTROL_HEIGHT
        }))
}

pub(super) fn expanded_trigger(mut trigger: Stateful<Div>, theme: Theme) -> Stateful<Div> {
    // Ghost and outline buttons have a transparent fill. Leave custom triggers alone.
    if trigger.style().background == Some(gpui::transparent_black().into()) {
        trigger = trigger.bg(theme.muted);
    }
    trigger
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Trigger {
    Click,
    Hover,
    Tooltip,
}

struct PopupState {
    trigger: FocusHandle,
    popup: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    open: bool,
    preview: bool,
    keyboard_focus: bool,
    dismissed: bool,
    focus_on_open: Cell<bool>,
    transition: Option<Task<()>>,
}

impl PopupState {
    fn new(open: bool, child_focus: bool, cx: &App) -> Self {
        Self {
            trigger: cx.focus_handle().tab_index(0).tab_stop(!child_focus),
            popup: cx.focus_handle().tab_index(0).tab_stop(false),
            bounds: Rc::default(),
            open,
            preview: false,
            keyboard_focus: false,
            dismissed: false,
            focus_on_open: Cell::new(open),
            transition: None,
        }
    }

    fn hover(&mut self, over: bool, mode: Trigger, cx: &mut Context<Self>) {
        if mode == Trigger::Click {
            if over && !self.open && !self.preview {
                self.preview = true;
                cx.notify();
            }
            return;
        }
        self.transition = None;
        if over {
            self.dismissed = false;
        }
        if self.open == over {
            return;
        }
        if mode == Trigger::Tooltip {
            self.open = over;
            cx.notify();
            return;
        }
        // Preview cards wait before opening and stay open while crossing the gap.
        let delay = Duration::from_millis(if over { 600 } else { 300 });
        self.transition = Some(cx.spawn(async move |state, cx| {
            cx.background_executor().timer(delay).await;
            let _ = state.update(cx, |state, cx| {
                state.open = over;
                cx.notify();
            });
        }));
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.transition = None;
        self.open = false;
        self.preview = false;
        self.focus_on_open.set(false);
        self.dismissed = true;
        cx.notify();
    }
}

// Observe the gap without putting a hitbox over the controls underneath it.
fn track_preview(target: Bounds<Pixels>, state: Entity<PopupState>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |popup, _, window, _| {
            let area = target.union(&popup);
            let gap_x = target.right().min(popup.right())..target.left().max(popup.left());
            let gap_y = target.bottom().min(popup.bottom())..target.top().max(popup.top());
            // Allow diagonal movement just past the corner of a small trigger.
            let target = target.dilate(px(4.));
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                let p = event.position;
                if phase != DispatchPhase::Capture || target.contains(&p) || popup.contains(&p) {
                    return;
                }
                if area.contains(&p) && (gap_x.contains(&p.x) || gap_y.contains(&p.y)) {
                    return;
                }
                state.update(cx, PopupState::dismiss);
            });
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// Build expensive content only while open and return focus after a choice.
#[derive(Clone)]
pub struct PopoverHandle(Entity<PopupState>);

impl PopoverHandle {
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        Self(window.use_keyed_state(id.into(), cx, |_, cx| PopupState::new(false, false, cx)))
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.0.read(cx).open
    }

    pub fn trigger_bounds(&self, cx: &App) -> Bounds<Pixels> {
        self.0.read(cx).bounds.get()
    }

    pub fn dismiss(&self, window: &mut Window, cx: &mut App) {
        self.0.read(cx).trigger.clone().focus(window, cx);
        self.0.update(cx, PopupState::dismiss);
    }
}

pub struct Popover {
    id: ElementId,
    trigger: Stateful<Div>,
    pub(super) child_focus: bool,
    content: AnyElement,
    placement: Placement,
    title: Option<SharedString>,
    description: Option<SharedString>,
    default_open: bool,
    pinned: bool,
    open_on_hover: bool,
    initial_focus: Option<FocusHandle>,
    compact: Option<(Pixels, SharedString)>,
    handle: Option<PopoverHandle>,
}

impl Popover {
    /// A popover panel without a trigger or placement.
    pub fn surface(theme: Theme) -> Div {
        div()
            .occlude()
            .bg(theme.popover)
            .text_color(theme.foreground)
            .ui_text()
            .font_weight(FontWeight::NORMAL)
            .rounded(px(Theme::RADIUS_XL))
            .shadow(theme.popup_shadows())
    }

    pub fn new(
        id: impl Into<ElementId>,
        trigger: Stateful<Div>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            trigger,
            child_focus: false,
            content: content.into_any_element(),
            placement: Placement::new(OverlaySide::Bottom),
            title: None,
            description: None,
            default_open: false,
            pinned: false,
            open_on_hover: false,
            initial_focus: None,
            compact: None,
            handle: None,
        }
    }

    pub fn handle(mut self, handle: PopoverHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn header(
        mut self,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        self.title = Some(title.into());
        self.description = Some(description.into());
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Keep the panel visible beside its trigger in the parent's layout.
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }

    /// Preview without moving focus. A click keeps the popover open until dismissed.
    pub fn open_on_hover(mut self) -> Self {
        self.open_on_hover = true;
        self
    }

    pub fn initial_focus(mut self, handle: &FocusHandle) -> Self {
        self.initial_focus = Some(handle.clone());
        self
    }

    /// Let the content supply its own padding and accessible name without a visible header.
    pub fn compact(mut self, width: Pixels, label: impl Into<SharedString>) -> Self {
        self.compact = Some((width, label.into()));
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.render_trigger(Trigger::Click, theme, window, cx)
    }

    fn panel(
        mode: Trigger,
        title: Option<SharedString>,
        description: Option<SharedString>,
        bounds: Rc<Cell<Bounds<Pixels>>>,
        theme: Theme,
    ) -> Stateful<Div> {
        if mode == Trigger::Tooltip {
            div()
                .id("popup")
                .role(Role::Tooltip)
                .debug_selector(|| "tooltip".into())
                .child(super::tooltip::pointer(bounds, theme))
                .flex()
                .items_center()
                .gap(px(6.))
                .max_w(px(320.))
                .px_2()
                .py_1()
                .rounded(px(Theme::RADIUS_MD))
                .bg(theme.foreground)
                .text_color(theme.background)
                .meta_text()
        } else {
            Self::surface(theme)
                .id("popup")
                .role(Role::Dialog)
                .debug_selector(|| "popover".into())
                .p_3()
                .flex()
                .flex_col()
                .gap_3()
                .w(px(288.))
                .when_some(title, |s, title| {
                    s.aria_label(title.clone()).child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .heading_text()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .when_some(description, |s, description| {
                                s.child(div().text_color(theme.muted_foreground).child(description))
                            }),
                    )
                })
        }
    }

    fn render_pinned(self, mode: Trigger, theme: Theme) -> Stateful<Div> {
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let trigger = if mode == Trigger::Click {
            expanded_trigger(self.trigger.aria_expanded(true), theme)
        } else {
            self.trigger
        };
        let placement = self.placement;
        let panel = Self::panel(mode, self.title, self.description, bounds.clone(), theme)
            .when_some(self.compact, |s, (width, label)| {
                s.w(width).p_0().aria_label(label)
            })
            .max_w_full()
            .when_else(
                placement.side.horizontal(),
                |s| s.top(px(placement.align_offset)),
                |s| s.left(px(placement.align_offset)),
            )
            .child(self.content);
        div()
            .on_children_prepainted(move |children, _, _| {
                if let Some(first) = children.first() {
                    bounds.set(*first);
                }
            })
            .id(self.id)
            .flex()
            .max_w_full()
            .gap(px(placement.offset))
            .map(|s| match placement.side {
                OverlaySide::Top => s.flex_col_reverse(),
                OverlaySide::Bottom => s.flex_col(),
                OverlaySide::Left => s.flex_row_reverse(),
                OverlaySide::Right => s.flex_row(),
            })
            .map(|s| match placement.align {
                OverlayAlign::Start => s.items_start(),
                OverlayAlign::Center => s.items_center(),
                OverlayAlign::End => s.items_end(),
            })
            .child(trigger)
            .child(panel)
    }

    pub(super) fn render_trigger(
        self,
        mode: Trigger,
        theme: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        if self.pinned {
            return self.render_pinned(mode, theme);
        }
        let state = match self.handle {
            Some(handle) => handle.0,
            None => window.use_keyed_state(self.id.clone(), cx, |_, cx| {
                PopupState::new(self.default_open, self.child_focus, cx)
            }),
        };
        let focused = if self.child_focus {
            state.read(cx).trigger.contains_focused(window, cx)
        } else {
            state.read(cx).trigger.is_focused(window)
        };
        // A pointer move can precede the click that blurs a keyboard-focused link.
        // Keep tracking its focus until that blur so the preview is dismissed.
        let keyboard_focus =
            focused && (window.last_input_was_keyboard() || state.read(cx).keyboard_focus);
        if mode == Trigger::Hover && state.read(cx).keyboard_focus != keyboard_focus {
            state.update(cx, |state, cx| {
                state.keyboard_focus = keyboard_focus;
                if keyboard_focus {
                    state.hover(true, mode, cx);
                } else if !focused {
                    state.dismiss(cx);
                }
            });
        }
        let data = state.read(cx);
        let bounds = data.bounds.clone();
        let target = bounds.get();
        let clickable = mode == Trigger::Click;
        let open = data.open
            || data.preview
            || (mode == Trigger::Tooltip && !data.dismissed && keyboard_focus);
        // An initially open popover needs its trigger's first layout before it can anchor.
        let visible = open && !target.is_empty();
        if visible && data.focus_on_open.take() {
            let state = state.clone();
            let popup = data.popup.clone();
            window.on_next_frame(move |window, cx| {
                if state.read(cx).open && popup.is_rendered(window) {
                    if let Some(handle) = self.initial_focus
                        && handle.is_rendered(window)
                    {
                        handle.focus(window, cx);
                        return;
                    }
                    popup.focus(window, cx);
                    window.focus_next(cx);
                    if !popup.contains_focused(window, cx) {
                        popup.focus(window, cx);
                    }
                }
            });
        }
        let hover_listener = {
            let state = state.clone();
            move |over: &bool, _: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| state.hover(*over, mode, cx));
            }
        };
        let trigger = self
            .trigger
            .track_focus(&data.trigger)
            .when(!clickable || self.open_on_hover, |s| {
                s.on_hover(hover_listener.clone())
            })
            .when(mode == Trigger::Tooltip && !self.child_focus, |s| {
                let state = state.clone();
                s.on_click(move |_, _, cx| state.update(cx, PopupState::dismiss))
            })
            .when(clickable, |s| {
                let state = state.clone();
                s.aria_expanded(open)
                    .when(open, |s| expanded_trigger(s, theme))
                    .on_click(move |_, _, cx| {
                        state.update(cx, |state, cx| {
                            state.open = !state.open;
                            state.preview = false;
                            state.dismissed = false;
                            state.focus_on_open.set(state.open);
                            cx.notify();
                        });
                    })
            })
            .on_key_down({
                let state = state.clone();
                move |event, _, cx| {
                    if event.keystroke.key == "tab" {
                        state.update(cx, |state, _| state.dismissed = false);
                    }
                }
            });
        div()
            .on_children_prepainted(move |children, window, _| {
                if let Some(first) = children.first()
                    && bounds.replace(*first) != *first
                    && open
                {
                    window.on_next_frame(|window, _| window.refresh());
                }
            })
            .id(self.id)
            .flex()
            .child(trigger)
            // Dismiss before a child menu handles the event and stops propagation.
            .when(self.child_focus, |s| {
                let pointer = state.clone();
                let keyboard = state.clone();
                s.capture_any_mouse_down(move |_, _, cx| pointer.update(cx, PopupState::dismiss))
                    .capture_key_down(move |_, _, cx| keyboard.update(cx, PopupState::dismiss))
            })
            .when(visible, |s| {
                let mut placement = self.placement;
                let popup = Self::panel(
                    mode,
                    self.title,
                    self.description,
                    data.bounds.clone(),
                    theme,
                )
                .when_some(self.compact, |s, (width, label)| {
                    let margin = px(5.);
                    let viewport = window.viewport_size().width;
                    let width = width.min(viewport - margin * 2.).max(px(0.));
                    if placement.align == OverlayAlign::Start && !placement.side.horizontal() {
                        let left = target.left() + px(placement.align_offset);
                        let max_left = (viewport - margin - width).max(margin);
                        placement.align_offset =
                            (left.clamp(margin, max_left) - target.left()).into();
                    }
                    s.w(width).p_0().aria_label(label)
                })
                .child(self.content)
                .when(data.preview, |s| {
                    s.child(track_preview(target, state.clone()))
                })
                .when(mode == Trigger::Hover, |s| s.on_hover(hover_listener))
                .when(clickable, |s| {
                    let state = state.clone();
                    s.tab_group()
                        .track_focus(&data.popup)
                        .on_mouse_down_out(move |event, _, cx| {
                            if !target.contains(&event.position) {
                                state.update(cx, PopupState::dismiss);
                            }
                        })
                });
                s.child(deferred(placement.anchor(target).child(popup)).with_priority(2))
                    .on_key_down({
                        let state = state.clone();
                        move |event, window, cx| {
                            if event.keystroke.key == "escape" {
                                if !self.child_focus {
                                    state.read(cx).trigger.clone().focus(window, cx);
                                }
                                state.update(cx, PopupState::dismiss);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "tab" && clickable {
                                let state = state.clone();
                                window.on_next_frame(move |window, cx| {
                                    if !state.read(cx).popup.contains_focused(window, cx) {
                                        state.update(cx, PopupState::dismiss);
                                    }
                                });
                            }
                        }
                    })
            })
    }
}
