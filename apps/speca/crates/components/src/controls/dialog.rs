use std::{rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, Entity, FocusHandle, FontWeight,
    MouseButton, Pixels, Role, SharedString, Size, Window, anchored, black, container_query,
    deferred, div, point, prelude::*, px,
};

use super::{Listener, drawer::DragHandle};
use crate::{Button, ButtonSize, ButtonVariant, Icon, OverlaySide, Theme, UiText};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DialogAction {
    Cancel,
    Confirm,
}

pub(super) enum Layout {
    Center,
    Popup(Size<Pixels>),
    Alert {
        small: bool,
        media: Option<Icon>,
    },
    Sheet {
        side: OverlaySide,
        width: Option<f32>,
        show_header: bool,
    },
    Drawer {
        side: OverlaySide,
        modal: bool,
        handle: Option<DragHandle>,
    },
}

/// Render while open. The owner handles cancellation and confirmation.
pub struct Dialog {
    pub(super) id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    body: Option<AnyElement>,
    footer: Option<AnyElement>,
    cancel: Option<SharedString>,
    confirm: Option<SharedString>,
    confirm_variant: ButtonVariant,
    confirm_disabled: bool,
    submit_field: Option<FocusHandle>,
    show_close: bool,
    inline: bool,
    content_gap: f32,
    on_action: Rc<Listener<DialogAction>>,
}

#[derive(Clone)]
struct FocusScope {
    start: FocusHandle,
    end: FocusHandle,
    previous: Option<FocusHandle>,
}

impl FocusScope {
    fn step(&self, reverse: bool, window: &mut Window, cx: &mut App) {
        if reverse {
            window.focus_prev(cx)
        } else {
            window.focus_next(cx)
        }
        if !self.start.contains_focused(window, cx) {
            if reverse {
                self.end.focus(window, cx);
                window.focus_prev(cx);
            } else {
                self.start.focus(window, cx);
                window.focus_next(cx);
            }
            if !self.start.contains_focused(window, cx) {
                self.start.focus(window, cx);
            }
        }
    }
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            body: None,
            footer: None,
            cancel: None,
            confirm: None,
            confirm_variant: ButtonVariant::Default,
            confirm_disabled: false,
            submit_field: None,
            show_close: true,
            inline: false,
            content_gap: 16.,
            on_action: Rc::new(|_, _, _| {}),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn body(mut self, child: impl IntoElement) -> Self {
        self.body = Some(child.into_any_element());
        self
    }

    pub fn footer(mut self, child: impl IntoElement) -> Self {
        self.footer = Some(child.into_any_element());
        self
    }

    pub fn cancel(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel = Some(label.into());
        self
    }

    pub fn confirm(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm = Some(label.into());
        self
    }

    pub fn confirm_disabled(mut self, disabled: bool) -> Self {
        self.confirm_disabled = disabled;
        self
    }

    pub fn confirm_variant(mut self, variant: ButtonVariant) -> Self {
        self.confirm_variant = variant;
        self
    }

    pub fn confirm_on_enter(mut self, field: &FocusHandle) -> Self {
        self.submit_field = Some(field.clone());
        self
    }

    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Constrain the panel and backdrop to the parent without taking over
    /// window focus, handling dismissal keys or animating the entrance.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    pub fn content_gap(mut self, gap: f32) -> Self {
        self.content_gap = gap;
        self
    }

    pub fn on_action(
        mut self,
        handler: impl Fn(&DialogAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Rc::new(handler);
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        self.render_panel(Layout::Center, theme, window, cx)
    }

    /// Center a custom body within its parent, keeping the dialog's focus and dismissal behavior.
    pub fn render_popup(
        self,
        size: Size<Pixels>,
        theme: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.render_panel(Layout::Popup(size), theme, window, cx)
    }

    pub(super) fn render_panel(
        self,
        layout: Layout,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        if self.inline {
            return container_query(move |size, _, cx| self.layer(layout, t, size, None, cx))
                .absolute()
                .inset_0()
                .into_any_element();
        }
        let scope = window.use_keyed_state::<FocusScope>(self.id.clone(), cx, |window, cx| {
            let start = cx.focus_handle().tab_index(0).tab_stop(false);
            let end = cx.focus_handle().tab_index(isize::MAX).tab_stop(false);
            let current = cx.weak_entity();
            window.on_next_frame(move |window, cx| {
                if let Some(scope) = current.upgrade() {
                    let scope: FocusScope = scope.read(cx).clone();
                    if scope.start.is_rendered(window) {
                        scope.start.focus(window, cx);
                        scope.step(false, window, cx);
                    }
                }
            });
            FocusScope {
                start,
                end,
                previous: window.focused(cx),
            }
        });
        self.layer(layout, t, window.viewport_size(), Some(scope), cx)
    }

    fn layer(
        self,
        layout: Layout,
        t: Theme,
        size: Size<Pixels>,
        scope: Option<Entity<FocusScope>>,
        cx: &mut App,
    ) -> AnyElement {
        let previous = scope
            .as_ref()
            .and_then(|scope| scope.read(cx).previous.clone());
        let action: Rc<Listener<DialogAction>> = Rc::new(move |event, window, cx| {
            if let Some(handle) = &previous
                && handle.is_rendered(window)
            {
                handle.focus(window, cx);
            }
            (self.on_action)(event, window, cx);
        });
        let cancel = {
            let action = action.clone();
            move |window: &mut Window, cx: &mut App| action(&DialogAction::Cancel, window, cx)
        };

        let alert = matches!(layout, Layout::Alert { .. });
        let small = matches!(layout, Layout::Alert { small: true, .. });
        let modal = !matches!(layout, Layout::Drawer { modal: false, .. });
        let side = match &layout {
            Layout::Sheet { side, .. } | Layout::Drawer { side, .. } => Some(*side),
            _ => None,
        };
        let drawer = matches!(layout, Layout::Drawer { .. });
        let sheet = matches!(layout, Layout::Sheet { .. });
        let popup = matches!(layout, Layout::Popup(_));
        let show_header = !popup
            && !matches!(
                layout,
                Layout::Sheet {
                    show_header: false,
                    ..
                }
            );
        let show_close = self.show_close && !drawer && !alert;
        let narrow = size.width < px(640.);
        let center_header =
            (alert && (small || narrow)) || (drawer && !side.is_some_and(OverlaySide::horizontal));
        let description = self.description.clone();
        let mut header = div()
            .flex()
            .flex_col()
            .gap_1()
            .when(side.is_some(), |s| s.p_4())
            .when(center_header, |s| s.items_center().text_center())
            .child(
                div()
                    .when(show_close, |s| s.pr(px(32.)))
                    .heading_text()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title.clone()),
            )
            .when_some(self.description, |s, text| {
                s.child(div().text_color(t.muted_foreground).child(text))
            });
        if let Layout::Alert {
            media: Some(icon), ..
        } = layout
        {
            header = div()
                .flex()
                .gap_3()
                .when_else(
                    center_header,
                    |s| s.flex_col().items_center(),
                    |s| s.items_start(),
                )
                .child(
                    div()
                        .size(px(36.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(Theme::RADIUS_LG))
                        .bg(t.muted)
                        .child(icon.render(20., t.foreground)),
                )
                .child(header.min_w_0());
        }

        let submit = action.clone();
        let footer = self.footer.or_else(|| {
            if self.cancel.is_none() && self.confirm.is_none() {
                return None;
            }
            Some(
                div()
                    .flex()
                    .flex_none()
                    .gap_2()
                    .when(side.is_some(), |s| s.flex_col())
                    .when(narrow && side.is_none() && !small, |s| s.flex_col_reverse())
                    .when(!narrow && side.is_none(), |s| s.justify_end())
                    .when_some(self.cancel, |s, label| {
                        let cancel = cancel.clone();
                        s.child(
                            Button::new("cancel", label)
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_, w, cx| cancel(w, cx))
                                .render(t)
                                .when(small, |s| s.flex_1()),
                        )
                    })
                    .when_some(self.confirm, |s, label| {
                        s.child(
                            Button::new("confirm", label)
                                .variant(self.confirm_variant)
                                .disabled(self.confirm_disabled)
                                .on_click(move |_, w, cx| action(&DialogAction::Confirm, w, cx))
                                .render(t)
                                .debug_selector(|| "dialog-confirm".into())
                                .when(small, |s| s.flex_1()),
                        )
                    })
                    .into_any_element(),
            )
        });
        let mut shadows = t.shadow_xl();
        if side.is_none() {
            shadows.push(t.surface_ring());
        }
        let mut panel = div()
            .id(self.id)
            .occlude()
            .role(if alert {
                Role::AlertDialog
            } else {
                Role::Dialog
            })
            .aria_label(self.title)
            .when_some(description, |s, text| s.aria_description(text))
            .debug_selector(|| "dialog-panel".into())
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .bg(t.popover)
            .text_color(t.foreground)
            .ui_text()
            .shadow(shadows)
            .when(side.is_none() && !popup, |s| {
                s.p_4().gap(px(self.content_gap))
            })
            .when(drawer, |s| {
                s.border_1()
                    .border_color(if t.dark { t.border } else { t.popover })
            })
            .when(sheet, |s| s.border_color(t.border))
            .tab_group()
            .when_some(scope.clone(), |s, scope| {
                let cancel = cancel.clone();
                s.when(modal, |s| s.key_context("Dialog"))
                    .track_focus(&scope.read(cx).start)
                    .on_key_down(move |event, window, cx| {
                        match event.keystroke.key.as_str() {
                            "escape" => cancel(window, cx),
                            "enter"
                                if self
                                    .submit_field
                                    .as_ref()
                                    .is_some_and(|handle| handle.is_focused(window)) =>
                            {
                                if !self.confirm_disabled {
                                    submit(&DialogAction::Confirm, window, cx);
                                }
                                window.prevent_default();
                            }
                            "tab" if modal => scope.read(cx).clone().step(
                                event.keystroke.modifiers.shift,
                                window,
                                cx,
                            ),
                            _ => return,
                        }
                        cx.stop_propagation();
                    })
            })
            .when(show_header, |s| s.child(header.flex_none()))
            .when_some(self.body, |s, body| {
                if popup {
                    return s.child(body);
                }
                s.child(
                    div()
                        .id("body")
                        .min_h_0()
                        .overflow_y_scroll()
                        .when(side.is_some_and(OverlaySide::horizontal), |s| s.flex_1())
                        // Leave room for focus rings on fields at the edges of a form.
                        .when(side.is_none(), |s| s.m(px(-4.)).p_1())
                        .child(body),
                )
            })
            .when_some(footer, |s, footer| {
                if side.is_none() {
                    return s.child(footer);
                }
                s.child(div().flex_none().mt_auto().p_4().child(footer))
            })
            .when(show_close, |s| {
                let cancel = cancel.clone();
                s.child(
                    Button::new("close", "Close")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSmall)
                        .icon(Icon::Close)
                        .icon_color(t.muted_foreground)
                        .on_click(move |_, w, cx| cancel(w, cx))
                        .render(t)
                        .absolute()
                        .top_3()
                        .right_3(),
                )
            })
            .when_some(scope, |s, scope| {
                s.child(div().id("end").absolute().track_focus(&scope.read(cx).end))
            });
        let mut layer = div()
            .flex()
            .flex_none()
            .w(size.width)
            .h(size.height)
            .when(self.inline, |s| s.overflow_hidden());
        if modal {
            layer = layer.child(
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .bg(black().opacity(0.3))
                    .when(!self.inline, |s| {
                        s.on_mouse_down(MouseButton::Left, {
                            let cancel = cancel.clone();
                            move |_, window, cx| {
                                if !alert {
                                    cancel(window, cx);
                                }
                                window.prevent_default();
                                cx.stop_propagation();
                            }
                        })
                    }),
            );
        }
        if let Layout::Popup(extent) = layout {
            return layer
                .absolute()
                .inset_0()
                .size_full()
                .justify_center()
                .items_center()
                .child(
                    panel
                        .w(extent.width)
                        .h(extent.height)
                        .rounded(px(Theme::RADIUS_XL))
                        .overflow_hidden(),
                )
                .into_any_element();
        }
        let mut drag_offset = px(0.);
        if let Some(side) = side {
            layer = layer
                .when(drawer, |s| s.p_2())
                .when(!side.horizontal(), |s| s.flex_col())
                .when(
                    matches!(side, OverlaySide::Bottom | OverlaySide::Right),
                    |s| s.justify_end(),
                );
            let width = match layout {
                Layout::Sheet {
                    width: Some(width), ..
                } => px(width).min(size.width),
                _ if narrow => size.width * 0.75,
                _ => px(384.),
            };
            panel = panel
                .when_else(
                    drawer,
                    |s| s.rounded(px(Theme::RADIUS_XL)),
                    |s| match side {
                        OverlaySide::Left => s.border_r_1(),
                        OverlaySide::Right => s.border_l_1(),
                        OverlaySide::Top => s.border_b_1(),
                        OverlaySide::Bottom => s.border_t_1(),
                    },
                )
                .when_else(
                    side.horizontal(),
                    |s| s.w(width).h_full(),
                    |s| {
                        s.w_full()
                            .max_h((size.height - px(if drawer { 96. } else { 16. })).max(px(0.)))
                    },
                );
            if let Layout::Drawer {
                handle: Some(handle),
                ..
            } = layout
            {
                let available = if side.horizontal() {
                    size.width - px(16.)
                } else {
                    size.height - px(96.)
                }
                .max(px(0.));
                drag_offset = handle.offset(cx);
                if let Some(extent) = handle.extent(cx, available) {
                    panel = panel.when_else(side.horizontal(), |s| s.w(extent), |s| s.h(extent));
                }
                panel = match side {
                    OverlaySide::Bottom => panel.pt_3(),
                    OverlaySide::Top => panel.pb_3(),
                    OverlaySide::Left => panel.pr_3(),
                    OverlaySide::Right => panel.pl_3(),
                }
                .child(handle.render(side, t, cancel));
            }
        } else {
            layer = layer.justify_center().items_center();
            let width = if alert && (small || narrow) {
                px(320.).min(size.width)
            } else if narrow {
                (size.width - px(32.)).max(px(0.))
            } else {
                px(448.)
            };
            panel = panel
                .rounded(px(Theme::RADIUS_XL))
                .max_h((size.height - px(32.)).max(px(0.)))
                .w(width);
        }
        let translate = move |s: gpui::Stateful<gpui::Div>, offset: Pixels| match side {
            Some(OverlaySide::Left) => s.left(-offset),
            Some(OverlaySide::Right) => s.left(offset),
            Some(OverlaySide::Top) => s.top(-offset),
            Some(OverlaySide::Bottom) => s.top(offset),
            None => s,
        };
        if self.inline {
            return layer
                .child(translate(panel, drag_offset))
                .into_any_element();
        }
        let animation = Animation::new(Duration::from_millis(if drawer {
            450
        } else if side.is_some() {
            200
        } else {
            100
        }));
        let panel = panel.with_animation("appear", animation, move |s, progress| {
            let offset = drag_offset + px(40. * (1. - progress).powi(3));
            translate(s.opacity(progress), offset)
        });
        deferred(
            anchored()
                .position(point(px(0.), px(0.)))
                .child(layer.child(panel)),
        )
        .with_priority(1)
        .into_any_element()
    }
}

#[cfg(all(test, debug_assertions))]
mod tests;
