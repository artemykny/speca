use gpui::{
    AnyElement, App, ClickEvent, Context, Div, ElementId, FontWeight, PathPromptOptions, Role,
    SharedString, Stateful, Window, div, prelude::*, px,
};

use super::{Listener, interactive, trace::activity_title};
use crate::{Button, ButtonSize, ButtonVariant, Icon, Theme, UiText};

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum AttachmentSize {
    Default,
    Small,
    #[strum(serialize = "Extra small")]
    ExtraSmall,
}

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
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
            AttachmentSize::Small => (6., 8., 32.),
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
            Theme::RADIUS_MD
        } else {
            Theme::RADIUS_LG
        });
        let body = div()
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
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(activity_title(self.title.clone(), busy)),
                    )
                    .when_some(self.description, |s, text| {
                        s.child(
                            div()
                                .mt(px(2.))
                                .truncate()
                                .meta_text()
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
            .when_else(small, |s| s.meta_text(), |s| s.ui_text())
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

#[derive(Clone)]
pub struct AttachmentFile {
    pub name: String,
    pub size: u64,
}

impl AttachmentFile {
    pub fn chip(&self, index: usize) -> Attachment {
        Attachment::new(index, self.name.clone())
            .size(AttachmentSize::Small)
            .icon(Icon::FileText)
            .max_content_width(160.)
            .description(format!("{} KB", (self.size as f64 / 1024.).round().max(1.)))
    }
}

/// Report the names and sizes of selected files. Cancelling skips `finish`.
pub fn pick_files<T: 'static>(
    cx: &mut Context<T>,
    finish: impl FnOnce(&mut T, Result<Vec<AttachmentFile>, &'static str>, &mut Context<T>) + 'static,
) {
    let paths = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: true,
        prompt: Some("Attach".into()),
    });
    cx.spawn(async move |view, cx| {
        let result = match paths.await {
            Ok(Ok(None)) => return,
            Ok(Ok(Some(paths))) => {
                cx.background_executor()
                    .spawn(async move {
                        paths
                            .into_iter()
                            .map(|path| {
                                let name = path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .into_owned();
                                let size = path
                                    .metadata()
                                    .map_err(|_| "Could not read the file metadata")?
                                    .len();
                                Ok(AttachmentFile { name, size })
                            })
                            .collect()
                    })
                    .await
            }
            _ => Err("Could not open the file picker"),
        };
        _ = view.update(cx, |view, cx| {
            finish(view, result, cx);
            cx.notify();
        });
    })
    .detach();
}
