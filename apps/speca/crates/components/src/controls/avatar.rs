use crate::{Icon, Theme, UiText};
use gpui::{BoxShadow, Div, ImageSource, ObjectFit, SharedString, div, img, prelude::*, px};

fn ring(t: Theme) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), t.background).spread_radius(px(2.))]
}

#[derive(Clone, Copy, Default, PartialEq, Eq, strum::VariantNames, strum::VariantArray)]
pub enum AvatarSize {
    Small,
    #[default]
    Default,
    Large,
}

impl AvatarSize {
    fn diameter(self) -> f32 {
        match self {
            Self::Small => 24.,
            Self::Default => 32.,
            Self::Large => 40.,
        }
    }
}

pub struct Avatar {
    fallback: SharedString,
    source: Option<ImageSource>,
    size: AvatarSize,
    badge: Option<Option<Icon>>,
}

impl Avatar {
    pub fn new(fallback: impl Into<SharedString>) -> Self {
        Self {
            fallback: fallback.into(),
            source: None,
            size: AvatarSize::Default,
            badge: None,
        }
    }

    pub fn image(mut self, image: impl Into<ImageSource>) -> Self {
        self.source = Some(image.into());
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn badge(mut self, icon: Option<Icon>) -> Self {
        self.badge = Some(icon);
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        let small = self.size == AvatarSize::Small;
        let diameter = self.size.diameter();
        div()
            .relative()
            .flex()
            .flex_none()
            .size(px(diameter))
            .rounded_full()
            .items_center()
            .justify_center()
            .bg(theme.muted)
            .when_else(small, |s| s.meta_text(), |s| s.ui_text())
            .text_color(theme.muted_foreground)
            .child(self.fallback)
            .when_some(self.source, |s, source| {
                s.child(
                    img(source)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded_full()
                        .object_fit(ObjectFit::Cover),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .border_1()
                    .rounded_full()
                    .border_color(theme.border),
            )
            .when_some(self.badge, |s, icon| {
                s.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .right_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(2. + diameter / 4.))
                        .rounded_full()
                        .shadow(ring(theme))
                        .bg(theme.primary)
                        .when_some(icon.filter(|_| !small), |s, i| {
                            s.child(i.render(8., theme.primary_foreground))
                        }),
                )
            })
    }
}

pub struct AvatarGroup {
    avatars: Vec<Avatar>,
    overflow: usize,
}

impl AvatarGroup {
    pub fn new(avatars: impl IntoIterator<Item = Avatar>) -> Self {
        Self {
            avatars: avatars.into_iter().collect(),
            overflow: 0,
        }
    }

    pub fn overflow(mut self, count: usize) -> Self {
        self.overflow = count;
        self
    }

    pub fn render(self, t: Theme) -> Div {
        let size = if self.avatars.iter().any(|a| a.size == AvatarSize::Small) {
            AvatarSize::Small
        } else if self.avatars.iter().any(|a| a.size == AvatarSize::Large) {
            AvatarSize::Large
        } else {
            AvatarSize::Default
        };
        let count = self.avatars.len();
        div()
            .flex()
            .children(
                self.avatars
                    .into_iter()
                    .enumerate()
                    .map(|(i, a)| a.render(t).shadow(ring(t)).when(i > 0, |s| s.ml(px(-8.)))),
            )
            .when(self.overflow > 0, |s| {
                s.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .when(count > 0, |s| s.ml(px(-8.)))
                        .size(px(size.diameter()))
                        .rounded_full()
                        .shadow(ring(t))
                        .bg(t.muted)
                        .when_else(
                            size == AvatarSize::Small,
                            |s| s.meta_text(),
                            |s| s.ui_text(),
                        )
                        .text_color(t.muted_foreground)
                        .child(format!("+{}", self.overflow)),
                )
            })
    }
}
