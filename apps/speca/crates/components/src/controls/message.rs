use gpui::{
    AnyElement, Div, ElementId, FontWeight, Hsla, Role, SharedString, Stateful, div, prelude::*, px,
};

use super::{Bubble, MessageAlign, trace::activity_title};
use crate::{Theme, UiText};

enum Content {
    Element(AnyElement),
    Bubble(Bubble),
}

#[derive(Default)]
pub struct Message {
    align: MessageAlign,
    avatar: Option<AnyElement>,
    avatar_at_top: bool,
    avatar_background: Option<Hsla>,
    gap: Option<f32>,
    header: Option<AnyElement>,
    content: Vec<Content>,
    footer: Option<AnyElement>,
    flush: bool,
}

impl ParentElement for Message {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content
            .extend(elements.into_iter().map(Content::Element));
    }
}

impl Message {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn group() -> Div {
        div().flex().flex_col().min_w_0().gap_2()
    }

    pub fn activity(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        theme: Theme,
    ) -> Stateful<Div> {
        let label = label.into();
        div()
            .id(id)
            .role(Role::Status)
            .aria_label(label.clone())
            .ui_text()
            .text_color(theme.muted_foreground)
            .child(activity_title(label, true))
    }

    pub fn align(mut self, align: MessageAlign) -> Self {
        self.align = align;
        self
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    pub fn avatar_at_top(mut self, top: bool) -> Self {
        self.avatar_at_top = top;
        self
    }

    pub fn avatar_background(mut self, color: Hsla) -> Self {
        self.avatar_background = Some(color);
        self
    }

    pub fn content_gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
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

    pub fn inset(mut self, inset: bool) -> Self {
        self.flush = !inset;
        self
    }

    pub fn bubble(mut self, bubble: Bubble) -> Self {
        self.flush |= bubble.is_ghost();
        self.content.push(Content::Bubble(bubble));
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        let end = self.align == MessageAlign::End;
        let meta = |content: AnyElement| {
            div()
                .flex()
                .min_w_0()
                .max_w_full()
                .items_center()
                .when(!self.flush, |s| s.px_3())
                .when(end, |s| s.justify_end())
                .meta_text()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.muted_foreground)
                .child(content)
        };
        div()
            .flex()
            .w_full()
            .min_w_0()
            .gap_2()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.foreground)
            .when(end, |s| s.flex_row_reverse())
            .when_some(self.avatar, |s, avatar| {
                s.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .overflow_hidden()
                        .min_w(px(32.))
                        .bg(self.avatar_background.unwrap_or(theme.muted))
                        .when_else(
                            self.avatar_at_top,
                            |s| s.self_start(),
                            |s| s.self_end().when(self.footer.is_some(), |s| s.mb_8()),
                        )
                        .child(avatar),
                )
            })
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(self.gap.unwrap_or(10.)))
                    .when(end, |s| s.items_end())
                    .when_some(self.header, |s, header| s.child(meta(header)))
                    .children(self.content.into_iter().map(|content| match content {
                        Content::Element(element) => element,
                        Content::Bubble(bubble) => {
                            bubble.align(self.align).render(theme).into_any_element()
                        }
                    }))
                    .when_some(self.footer, |s, footer| s.child(meta(footer))),
            )
    }
}
