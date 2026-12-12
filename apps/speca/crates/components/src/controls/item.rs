use crate::{Icon, Theme};
use gpui::{
    AnyElement, Div, FontWeight, ImageSource, ObjectFit, SharedString, div, img, prelude::*, px,
    transparent_black,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ItemVariant {
    Default,
    Outline,
    Muted,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ItemSize {
    Default,
    Small,
    ExtraSmall,
}

pub enum ItemMedia {
    Icon(Icon),
    Image(ImageSource),
    Custom(AnyElement),
}

pub struct Item {
    title: SharedString,
    description: Option<SharedString>,
    size: ItemSize,
    variant: ItemVariant,
    media: Option<ItemMedia>,
    actions: Vec<AnyElement>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
}

impl Item {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            size: ItemSize::Default,
            variant: ItemVariant::Default,
            media: None,
            actions: vec![],
            header: None,
            footer: None,
        }
    }

    pub fn size(mut self, value: ItemSize) -> Self {
        self.size = value;
        self
    }

    pub fn variant(mut self, value: ItemVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn media(mut self, value: ItemMedia) -> Self {
        self.media = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<SharedString>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl IntoElement) -> Self {
        self.actions.push(value.into_any_element());
        self
    }

    pub fn header(mut self, value: impl IntoElement) -> Self {
        self.header = Some(value.into_any_element());
        self
    }

    pub fn footer(mut self, value: impl IntoElement) -> Self {
        self.footer = Some(value.into_any_element());
        self
    }

    pub fn render(self, t: Theme) -> Div {
        let (x, y, gap, image) = match self.size {
            ItemSize::Default => (16., 14., 14., 40.),
            ItemSize::Small => (14., 12., 14., 32.),
            ItemSize::ExtraSmall => (10., 8., 8., 24.),
        };
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(gap))
            .px(px(x))
            .py(px(y))
            .rounded(px(Theme::RADIUS_2XL))
            .border_1()
            .border_color(if self.variant == ItemVariant::Outline {
                t.border
            } else {
                transparent_black()
            })
            .when(self.variant == ItemVariant::Muted, |s| {
                s.bg(t.muted.opacity(0.5))
            })
            .text_color(t.foreground)
            .text_size(px(14.))
            .line_height(px(20.))
            .children(self.header)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .w_full()
                    .items_center()
                    .gap(px(gap))
                    .when_some(self.media, |s, m| {
                        s.child(
                            div()
                                .flex_none()
                                .when(self.description.is_some(), |s| s.self_start().mt(px(2.)))
                                .child(match m {
                                    ItemMedia::Icon(i) => {
                                        i.render(16., t.foreground).into_any_element()
                                    }
                                    ItemMedia::Image(source) => img(source)
                                        .object_fit(ObjectFit::Cover)
                                        .size(px(image))
                                        .rounded(px(if self.size == ItemSize::ExtraSmall {
                                            Theme::RADIUS_LG
                                        } else {
                                            Theme::RADIUS_XL
                                        }))
                                        .into_any_element(),
                                    ItemMedia::Custom(el) => el,
                                }),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(if self.size == ItemSize::ExtraSmall {
                                2.
                            } else {
                                4.
                            }))
                            .child(
                                div()
                                    .truncate()
                                    .line_height(px(19.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(self.title),
                            )
                            .when_some(self.description, |s, d| {
                                s.child(
                                    div()
                                        .line_clamp(2)
                                        .font_weight(FontWeight::NORMAL)
                                        .text_color(t.muted_foreground)
                                        .child(d),
                                )
                            }),
                    )
                    .when(!self.actions.is_empty(), |s| {
                        s.child(div().flex().items_center().gap_2().children(self.actions))
                    }),
            )
            .children(self.footer)
    }
}

pub struct ItemGroup(Vec<Item>);
impl ItemGroup {
    pub fn new(items: impl IntoIterator<Item = Item>) -> Self {
        Self(items.into_iter().collect())
    }

    pub fn render(self, theme: Theme) -> Div {
        let space = self
            .0
            .iter()
            .map(|item| match item.size {
                ItemSize::Default => 16,
                ItemSize::Small => 10,
                ItemSize::ExtraSmall => 8,
            })
            .min()
            .unwrap_or_default();
        div()
            .flex()
            .flex_col()
            .gap(px(space as f32))
            .w_full()
            .children(self.0.into_iter().map(|item| item.render(theme)))
    }
}
