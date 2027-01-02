use crate::{Icon, Theme, UiText};
use gpui::{Div, SharedString, div, prelude::*, px};

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantArray, strum::VariantNames)]
pub enum MarkerVariant {
    Default,
    Separator,
    Border,
}

pub struct Marker {
    label: SharedString,
    icon: Option<Icon>,
    variant: MarkerVariant,
}

impl Marker {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            variant: MarkerVariant::Default,
        }
    }

    pub fn variant(mut self, variant: MarkerVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn render(self, t: Theme) -> Div {
        let separated = self.variant == MarkerVariant::Separator;
        let rule = || div().h_px().flex_1().min_w_0().bg(t.border);
        div()
            .flex()
            .w_full()
            .min_h(px(16.))
            .items_center()
            .gap_2()
            .meta_text()
            .text_color(t.muted_foreground)
            .when(self.variant == MarkerVariant::Border, |s| {
                s.border_b_1().border_color(t.border).pb_2()
            })
            .when(separated, |s| s.child(rule().mr_1()))
            .when_some(self.icon, |s, icon| {
                s.child(icon.render(14., t.muted_foreground))
            })
            .child(
                div()
                    .min_w_0()
                    .when(separated, |s| s.flex_none().text_center())
                    .child(self.label),
            )
            .when(separated, |s| s.child(rule().ml_1()))
    }
}
