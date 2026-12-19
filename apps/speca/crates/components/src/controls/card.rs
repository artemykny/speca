use crate::{Theme, UiText};
use gpui::{AnyElement, Div, FontWeight, SharedString, div, prelude::*, px};

#[derive(Clone, Copy, Default)]
pub enum CardSize {
    #[default]
    Default,
    Small,
}

#[derive(Default)]
pub struct Card {
    size: CardSize,
    title: Option<SharedString>,
    description: Option<SharedString>,
    action: Option<AnyElement>,
    content: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content.push(content.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn render(self, t: Theme) -> Div {
        let (padding, gap) = match self.size {
            CardSize::Default => (16., 12.),
            CardSize::Small => (10., 8.),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(gap))
            .p(px(padding))
            .bg(t.card)
            .border_1()
            .border_color(t.border.opacity(0.75))
            .rounded(px(Theme::RADIUS_LG))
            .overflow_hidden()
            .ui_text()
            .text_color(t.foreground)
            .when(
                self.title.is_some() || self.description.is_some() || self.action.is_some(),
                |s| {
                    s.child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex()
                                    .flex_1()
                                    .min_w_0()
                                    .flex_col()
                                    .gap(px(2.))
                                    .when_some(self.title, |s, title| {
                                        s.child(
                                            div()
                                                .heading_text()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(title),
                                        )
                                    })
                                    .when_some(self.description, |s, d| {
                                        s.child(div().text_color(t.muted_foreground).child(d))
                                    }),
                            )
                            .children(self.action),
                    )
                },
            )
            .children(self.content)
            .when_some(self.footer, |s, f| {
                s.child(div().flex().items_center().child(f))
            })
    }
}
