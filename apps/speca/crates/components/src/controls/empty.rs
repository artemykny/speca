use crate::{Icon, Theme, UiText};
use gpui::{AnyElement, Div, FontWeight, SharedString, div, prelude::*, px};

pub struct Empty {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<Icon>,
    media: Option<AnyElement>,
    content: Vec<AnyElement>,
}

impl Empty {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            media: None,
            content: vec![],
        }
    }

    pub fn description(mut self, value: impl Into<SharedString>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn icon(mut self, value: Icon) -> Self {
        self.icon = Some(value);
        self
    }

    pub fn media(mut self, value: impl IntoElement) -> Self {
        self.media = Some(value.into_any_element());
        self
    }

    pub fn content(mut self, value: impl IntoElement) -> Self {
        self.content.push(value.into_any_element());
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .gap_3()
            .min_w_0()
            .w_full()
            .p(px(24.))
            .ui_text()
            .text_color(theme.foreground)
            .when_some(self.icon, |s, i| {
                s.child(i.render(24., theme.muted_foreground))
            })
            .children(self.media)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .max_w(px(384.))
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .heading_text()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title),
                    )
                    .when_some(self.description, |s, d| {
                        s.child(div().text_color(theme.muted_foreground).child(d))
                    }),
            )
            .when(!self.content.is_empty(), |s| {
                s.child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .w_full()
                        .max_w(px(384.))
                        .min_w_0()
                        .children(self.content),
                )
            })
    }
}
