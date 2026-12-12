use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Role, SharedString, Stateful, Window,
    div, prelude::*, px,
};

use super::{Listener, interactive, trace::activity_title};
use crate::{Button, ButtonSize, ButtonVariant, Icon, Theme};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AttachmentSize {
    Default,
    Small,
    ExtraSmall,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AttachmentState {
    Idle,
    Uploading,
    Processing,
    Error,
    Done,
}

pub struct Attachment {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    media: Option<AnyElement>,
    icon: Option<Icon>,
    size: AttachmentSize,
    title_limit: Option<f32>,
    state: AttachmentState,
    vertical: bool,
    actions: Vec<AnyElement>,
    open: Option<Box<Listener<ClickEvent>>>,
    remove: Option<Box<Listener<ClickEvent>>>,
}

#[derive(IntoElement)]
struct AttachmentCard(Attachment, Theme);

impl RenderOnce for AttachmentCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window.use_state(cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx);
        let within = !focus.is_focused(window) && focus.contains_focused(window, cx);
        self.0.card(self.1, within).track_focus(focus)
    }
}

impl Attachment {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            media: None,
            icon: None,
            size: AttachmentSize::Default,
            title_limit: None,
            state: AttachmentState::Done,
            vertical: false,
            actions: Vec::new(),
            open: None,
            remove: None,
        }
    }

    pub fn group(id: impl Into<ElementId>) -> Stateful<Div> {
        div()
            .id(id)
            .flex()
            .min_w_0()
            .max_w_full()
            .gap_3()
            .py_1()
            .overflow_x_scroll()
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }

    pub fn max_content_width(mut self, width: f32) -> Self {
        self.title_limit = Some(width);
        self
    }

    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn on_open(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open = Some(Box::new(listener));
        self
    }

    pub fn on_remove(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.remove = Some(Box::new(listener));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .max_w_full()
            .child(AttachmentCard(self, theme))
    }

    fn card(self, theme: Theme, focused: bool) -> Div {
        let compact = self.size == AttachmentSize::ExtraSmall;
        let error = self.state == AttachmentState::Error;
        let busy = matches!(
            self.state,
            AttachmentState::Uploading | AttachmentState::Processing
        );
        let (padding, gap, media_size) = match self.size {
            AttachmentSize::Default => (8., 8., 40.),
            AttachmentSize::Small => (6., 10., 32.),
            AttachmentSize::ExtraSmall => (4., 6., 28.),
        };
        let has_media = self.media.is_some() || self.icon.is_some();
        let icon_size = if self.vertical {
            24.
        } else if compact {
            14.
        } else {
            16.
        };
        let radius = px(if compact {
            Theme::RADIUS_XL
        } else {
            Theme::RADIUS_2XL
        });
        let body =
            div()
                .flex()
                .min_w_0()
                .gap(px(gap))
                .when_else(
                    self.vertical,
                    |s| s.flex_col().w_full(),
                    |s| s.items_center(),
                )
                .when(has_media, |s| {
                    s.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .rounded(px(if compact {
                                Theme::RADIUS_MD
                            } else {
                                Theme::RADIUS_LG
                            }))
                            .overflow_hidden()
                            .size(px(if self.vertical {
                                118. - 2. * padding
                            } else {
                                media_size
                            }))
                            .bg(if error {
                                theme.destructive.opacity(0.1)
                            } else {
                                theme.muted
                            })
                            .child(self.media.unwrap_or_else(|| {
                                self.icon
                                    .unwrap_or(Icon::File)
                                    .render(
                                        icon_size,
                                        if error {
                                            theme.destructive
                                        } else {
                                            theme.foreground
                                        },
                                    )
                                    .into_any_element()
                            })),
                    )
                })
                .child(
                    div()
                        .min_w_0()
                        .max_w_full()
                        .when_some(self.title_limit, |s, width| s.max_w(px(width)))
                        .when(self.vertical, |s| s.px_1())
                        .child(div().truncate().font_weight(FontWeight::MEDIUM).child(
                            activity_title(self.title.clone(), busy, theme, theme.foreground),
                        ))
                        .when_some(self.description, |s, text| {
                            s.child(
                                div()
                                    .mt(px(2.))
                                    .truncate()
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(if error {
                                        theme.destructive.opacity(0.8)
                                    } else {
                                        theme.muted_foreground
                                    })
                                    .child(text),
                            )
                        }),
                );
        let small = self.size != AttachmentSize::Default;
        div()
            .relative()
            .flex()
            .flex_none()
            .gap(px(gap))
            .max_w_full()
            .when_else(
                self.vertical,
                |s| s.w(px(120.)).flex_col(),
                |s| s.min_w(px(160.)).items_center(),
            )
            .bg(theme.card)
            .border_1()
            .border_color(if error {
                theme.destructive.opacity(0.3)
            } else {
                theme.border
            })
            .when(self.state == AttachmentState::Idle, |s| s.border_dashed())
            .rounded(radius)
            .p(px(padding))
            .when(!has_media, |s| s.px(px(padding + 2.)))
            .text_size(px(if small { 12. } else { 14. }))
            .line_height(px(if small { 15. } else { 17.5 }))
            .text_color(theme.foreground)
            .child(body)
            .when(focused, |s| {
                s.child(
                    div()
                        .absolute()
                        .inset(px(-2.))
                        .rounded(radius + px(1.))
                        .border_1()
                        .border_color(theme.ring.opacity(0.3)),
                )
            })
            .when_some(self.open, |s, listener| {
                s.hover(|s| s.bg(theme.muted.opacity(0.5))).child(
                    interactive("open".into(), Role::Button, theme, false)
                        .absolute()
                        .inset_0()
                        .aria_label(self.title.clone())
                        .focus_visible(|s| s)
                        .on_click(listener),
                )
            })
            .when(self.remove.is_some() || !self.actions.is_empty(), |s| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .flex_none()
                        .block_mouse_except_scroll()
                        .when(self.vertical, |s| s.absolute().top_3().right_3().gap_1())
                        .children(self.actions)
                        .when_some(self.remove, |s, listener| {
                            s.child(
                                Button::new("remove", format!("Remove {}", self.title))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconExtraSmall)
                                    .icon(Icon::Close)
                                    .on_click(listener)
                                    .render(theme),
                            )
                        }),
                )
            })
    }
}
