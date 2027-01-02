use std::{
    collections::VecDeque,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    Anchor, App, ClickEvent, Context, Div, Entity, FontWeight, MouseButton, MouseUpEvent, Role,
    SharedString, Window, anchored, deferred, div, point, prelude::*, px,
};

use super::Listener;
use crate::{Button, ButtonSize, ButtonVariant, Icon, Spinner, Theme, UiText};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Neutral,
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    kind: ToastKind,
    timeout: Option<Duration>,
    timer: Option<(Instant, gpui::Task<()>)>,
    action: Option<(SharedString, Rc<Listener<ClickEvent>>)>,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            kind: ToastKind::Neutral,
            timeout: Some(Duration::from_secs(5)),
            timer: None,
            action: None,
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn timeout(mut self, duration: Option<Duration>) -> Self {
        self.timeout = duration;
        self
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(handler)));
        self
    }

    /// Display a fixed stack in the surrounding layout without scheduling timeouts.
    pub fn render_stack(toasts: &[Self], expanded: bool, theme: Theme) -> Div {
        Self::stack(toasts.iter().enumerate(), expanded, theme, None)
            .w(px(384.))
            .max_w_full()
    }

    fn stack<'a>(
        toasts: impl DoubleEndedIterator<Item = (usize, &'a Self)> + ExactSizeIterator,
        expanded: bool,
        theme: Theme,
        owner: Option<&Toaster>,
    ) -> Div {
        div().occlude().flex().flex_col().gap_3().children(
            toasts
                .rev()
                .take(3)
                .enumerate()
                .rev()
                .map(|(index, (id, toast))| {
                    let card = div()
                        .id(id)
                        .role(Role::Status)
                        .debug_selector(|| format!("toast-{index}"))
                        .flex()
                        .items_center()
                        .p_3()
                        .gap_2()
                        .w_full()
                        .rounded(px(Theme::RADIUS_XL))
                        .bg(theme.popover)
                        .text_color(theme.foreground)
                        .ui_text()
                        .border_1()
                        .border_color(theme.border)
                        .shadow(theme.shadow_lg());
                    if !expanded && index > 0 {
                        let inset = 0.05 * index as f32;
                        return card
                            .absolute()
                            .rounded(px(Theme::RADIUS_XL * (1. - index as f32 * 0.1)))
                            .left(gpui::relative(inset))
                            .w(gpui::relative(1. - inset * 2.))
                            .top(px(-12. * index as f32))
                            .h(gpui::relative(1. - 0.1 * index as f32));
                    }

                    let action = owner.cloned();
                    let close = owner.cloned();
                    card.when_some(owner, |card, owner| owner.draggable(id, card))
                        .children(toast.icon(theme))
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(toast.title.clone()),
                                )
                                .when_some(toast.description.clone(), |s, text| {
                                    s.child(
                                        div()
                                            .meta_text()
                                            .text_color(theme.muted_foreground)
                                            .child(text),
                                    )
                                }),
                        )
                        .when_some(toast.action.clone(), |s, (label, handler)| {
                            s.child(
                                Button::new("action", label)
                                    .size(ButtonSize::Small)
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |event, w, cx| {
                                        if let Some(action) = &action {
                                            action.dismiss(id, cx);
                                        }
                                        handler(event, w, cx);
                                    })
                                    .render(theme),
                            )
                        })
                        .child(
                            Button::new("dismiss", "Close toast")
                                .size(ButtonSize::IconSmall)
                                .variant(ButtonVariant::Ghost)
                                .icon(Icon::Close)
                                .icon_color(theme.muted_foreground)
                                .on_click(move |_, _, cx| {
                                    if let Some(close) = &close {
                                        close.dismiss(id, cx);
                                    }
                                })
                                .render(theme),
                        )
                }),
        )
    }

    fn icon(&self, theme: Theme) -> Option<gpui::AnyElement> {
        let icon = match self.kind {
            ToastKind::Neutral => return None,
            ToastKind::Success => Icon::CheckCircle,
            ToastKind::Info => Icon::Info,
            ToastKind::Warning => Icon::Warning,
            ToastKind::Error => Icon::XCircle,
            ToastKind::Loading => return Some(Spinner::new().render(theme).into_any_element()),
        };
        let color = if self.kind == ToastKind::Error {
            theme.destructive
        } else {
            theme.foreground
        };
        Some(icon.render(16., color).into_any_element())
    }

    fn set_paused(&mut self, id: usize, paused: bool, cx: &mut Context<ToastManager>) {
        let Some(remaining) = self.timeout.as_mut() else {
            return;
        };
        if self.kind == ToastKind::Loading || remaining.is_zero() {
            return;
        }
        let now = cx.background_executor().now();
        if paused {
            if let Some((started, _)) = self.timer.take() {
                *remaining = remaining
                    .saturating_sub(now - started)
                    .max(Duration::from_millis(1));
            }
        } else if self.timer.is_none() {
            let delay = *remaining;
            let task = cx.spawn(async move |entity, cx| {
                cx.background_executor().timer(delay).await;
                let _ = entity.update(cx, |manager, cx| manager.dismiss(id, cx));
            });
            self.timer = Some((now, task));
        }
    }
}

#[derive(Default)]
pub struct ToastManager {
    pending: VecDeque<(usize, Toast)>,
    next_id: usize,
    hover: bool,
    focused: bool,
    focus: Option<gpui::FocusHandle>,
    drag_start: Option<(usize, gpui::Point<gpui::Pixels>)>,
}

impl ToastManager {
    pub fn add(&mut self, mut toast: Toast, cx: &mut Context<Self>) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        toast.set_paused(id, self.hover || self.focused, cx);
        self.pending.push_back((id, toast));
        cx.notify();
        id
    }

    pub fn dismiss(&mut self, id: usize, cx: &mut Context<Self>) {
        self.pending.retain(|(key, _)| *key != id);
        if self.pending.is_empty() {
            self.hover = false;
            self.focused = false;
        }
        cx.notify();
    }

    fn update_timers(&mut self, cx: &mut Context<Self>) {
        for (id, toast) in &mut self.pending {
            toast.set_paused(*id, self.hover || self.focused, cx);
        }
        cx.notify();
    }
}

#[derive(Clone)]
pub struct Toaster(Entity<ToastManager>);

impl Toaster {
    pub fn new(id: impl Into<gpui::ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let manager = window.use_keyed_state(id, cx, |_, cx| ToastManager {
            focus: Some(cx.focus_handle().tab_stop(false)),
            ..Default::default()
        });
        let data = manager.read(cx);
        let focused = data
            .focus
            .as_ref()
            .is_some_and(|handle| handle.contains_focused(window, cx));
        if focused != data.focused {
            manager.update(cx, |state, cx| {
                state.focused = focused;
                state.update_timers(cx);
            });
        }
        Self(manager)
    }

    pub fn add(&self, toast: Toast, cx: &mut App) -> usize {
        self.0.update(cx, |state, cx| state.add(toast, cx))
    }

    pub fn dismiss(&self, id: usize, cx: &mut App) {
        self.0.update(cx, |state, cx| state.dismiss(id, cx))
    }

    fn draggable(&self, id: usize, card: gpui::Stateful<Div>) -> gpui::Stateful<Div> {
        let drag = self.clone();
        let start = self.clone();
        let finish = {
            move |event: &MouseUpEvent, _: &mut Window, cx: &mut App| {
                drag.0.update(cx, |state, cx| {
                    if let Some((key, origin)) = state.drag_start
                        && key == id
                    {
                        let delta = event.position - origin;
                        state.drag_start = None;
                        if delta.x.abs().max(delta.y.abs()) > px(48.) {
                            state.dismiss(id, cx);
                        }
                    }
                });
            }
        };
        card.on_mouse_down(MouseButton::Left, move |event, _, cx| {
            start
                .0
                .update(cx, |state, _| state.drag_start = Some((id, event.position)))
        })
        .on_mouse_up(MouseButton::Left, finish.clone())
        .on_mouse_up_out(MouseButton::Left, finish)
    }

    pub fn render(self, theme: Theme, window: &Window, cx: &App) -> impl IntoElement {
        let size = window.viewport_size();
        let data = self.0.read(cx);
        let width = px(384.).min(size.width - px(32.));
        let expanded = data.hover || data.focused;
        let hover = self.clone();
        let stack = Toast::stack(
            data.pending.iter().map(|(id, toast)| (*id, toast)),
            expanded,
            theme,
            Some(&self),
        )
        .id(("toaster", self.0.entity_id()))
        .when_some(data.focus.as_ref(), |s, focus| s.track_focus(focus))
        .w(width)
        .max_h(size.height - px(32.))
        .on_hover(move |over, _, cx| {
            hover.0.update(cx, |manager, cx| {
                manager.hover = *over;
                manager.update_timers(cx);
            })
        });
        deferred(
            anchored()
                .anchor(Anchor::BottomRight)
                .position(point(
                    if size.width < px(640.) {
                        (size.width + width) * 0.5
                    } else {
                        size.width - px(16.)
                    },
                    size.height - px(16.),
                ))
                .child(stack),
        )
        .with_priority(10)
    }
}

#[cfg(all(test, debug_assertions))]
mod tests;
