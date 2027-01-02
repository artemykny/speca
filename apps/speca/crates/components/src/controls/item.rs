use crate::{Icon, Theme, UiText};
use gpui::{
    AnyElement, Div, ElementId, FontWeight, Hsla, ImageSource, ObjectFit, SharedString, Stateful,
    div, img, prelude::*, px, transparent_black,
};

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum ItemVariant {
    Default,
    Outline,
    Muted,
}

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum ItemSize {
    Default,
    Small,
    #[strum(serialize = "Extra small")]
    ExtraSmall,
    Compact,
}

pub enum ItemMedia {
    Icon(Icon),
    Image(ImageSource),
    Custom(AnyElement),
}

pub struct Item {
    title: SharedString,
    title_suffix: Option<AnyElement>,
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
            title_suffix: None,
            description: None,
            size: ItemSize::Default,
            variant: ItemVariant::Default,
            media: None,
            actions: vec![],
            header: None,
            footer: None,
        }
    }

    pub fn compact(title: impl Into<SharedString>, icon: Icon, tint: Hsla) -> Self {
        Self::new(title)
            .size(ItemSize::Compact)
            .media(ItemMedia::Custom(icon.render(15., tint).into_any_element()))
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

    /// Keep a qualifier visible when a long title is truncated.
    pub fn title_suffix(mut self, suffix: impl IntoElement) -> Self {
        self.title_suffix = Some(suffix.into_any_element());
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

    /// Render the whole item as one button. Use non-interactive accessories
    /// inside it and keep independent buttons alongside the item.
    pub fn render_selectable(
        self,
        id: impl Into<ElementId>,
        selected: bool,
        t: Theme,
    ) -> Stateful<Div> {
        let title = self.title.clone();
        let description = self.description.clone();
        super::interactive_row(self.render(t).id(id), title, selected, t)
            .when_some(description, |s, text| s.aria_description(text))
    }

    pub fn render(self, t: Theme) -> Div {
        let compact = self.size == ItemSize::Compact;
        let (x, y, gap, image) = match self.size {
            ItemSize::Default => (12., 9., 9., 32.),
            ItemSize::Small => (8., 6., 7., 28.),
            ItemSize::ExtraSmall => (6., 3., 6., 22.),
            ItemSize::Compact => (6., 0., 6., 16.),
        };
        let two_lines = self.description.is_some();
        let media = self.media.map(|media| {
            div()
                .flex_none()
                .when(!compact && two_lines, |s| s.self_start().mt(px(2.)))
                .child(match media {
                    ItemMedia::Icon(i) => i.render(15., t.muted_foreground).into_any_element(),
                    ItemMedia::Image(source) => img(source)
                        .object_fit(ObjectFit::Cover)
                        .size(px(image))
                        .rounded(px(Theme::RADIUS_SM))
                        .into_any_element(),
                    ItemMedia::Custom(el) => el,
                })
        });
        let title = div()
            .truncate()
            .font_weight(if compact {
                FontWeight::NORMAL
            } else {
                FontWeight::MEDIUM
            })
            .child(super::selection::text(self.title));
        let title = if let Some(suffix) = self.title_suffix {
            div()
                .flex()
                .items_center()
                .min_w_0()
                .child(title.min_w_0())
                .child(suffix)
        } else {
            title
        };
        let summary = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .when(!compact, |s| s.gap(px(1.)))
            .child(title)
            .when_some(self.description, |s, text| {
                s.child(
                    div()
                        .when_else(
                            compact,
                            |s| s.truncate().compact_meta_text(),
                            |s| s.line_clamp(2).meta_text(),
                        )
                        .font_weight(FontWeight::NORMAL)
                        .text_color(t.muted_foreground)
                        .child(super::selection::text(text)),
                )
            });
        let body = div()
            .flex()
            .when_else(
                compact,
                |s| s.h(px(if two_lines { 40. } else { 22. })),
                |s| s.flex_wrap(),
            )
            .w_full()
            .items_center()
            .gap(px(gap))
            .children(media)
            .child(summary)
            .when(!self.actions.is_empty(), |s| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .when_else(compact, |s| s.flex_none().gap(px(6.)), |s| s.gap_2())
                        .children(self.actions),
                )
            });
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(gap))
            .px(px(x))
            .py(px(y))
            .rounded(px(Theme::RADIUS_MD))
            .when(!compact || self.variant == ItemVariant::Outline, |s| {
                s.border_1()
            })
            .border_color(if self.variant == ItemVariant::Outline {
                t.border
            } else {
                transparent_black()
            })
            .when(self.variant == ItemVariant::Muted, |s| s.bg(t.muted))
            .text_color(t.foreground)
            .when_else(
                compact,
                |s| s.compact_text().justify_center(),
                |s| s.ui_text(),
            )
            .children(self.header)
            .child(body)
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
                ItemSize::Default => 6,
                ItemSize::Small => 4,
                ItemSize::ExtraSmall => 2,
                ItemSize::Compact => 1,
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
