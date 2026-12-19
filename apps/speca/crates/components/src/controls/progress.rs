use crate::{Theme, UiText};
use gpui::{
    Div, ElementId, FontFeatures, FontWeight, Role, SharedString, Stateful, div, prelude::*, px,
    relative,
};

pub struct Progress {
    id: ElementId,
    value: f32,
    label: Option<SharedString>,
    value_text: Option<SharedString>,
}

impl Progress {
    pub fn new(id: impl Into<ElementId>, percent: f32) -> Self {
        Self {
            id: id.into(),
            value: percent.clamp(0., 100.),
            label: None,
            value_text: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn show_value(mut self, visible: bool) -> Self {
        self.value_text = visible.then(|| format!("{:.0}%", self.value).into());
        self
    }

    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_numeric_value(self.value.into())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .when_some(self.label.clone(), |s, l| s.aria_label(l))
            .when_some(self.value_text.clone(), |s, text| s.aria_value(text))
            .flex()
            .flex_col()
            .gap(px(6.))
            .w_full()
            .when(self.value_text.is_some() || self.label.is_some(), |s| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .ui_text()
                        .text_color(t.foreground)
                        .child(div().font_weight(FontWeight::MEDIUM).children(self.label))
                        .when_some(self.value_text, |s, text| {
                            s.child(
                                div()
                                    .meta_text()
                                    .font_features(FontFeatures(vec![("tnum".into(), 1)].into()))
                                    .text_color(t.muted_foreground)
                                    .child(text),
                            )
                        }),
                )
            })
            .child(
                div()
                    .h(px(4.))
                    .w_full()
                    .rounded_full()
                    .overflow_hidden()
                    .bg(t.secondary)
                    .child(
                        div()
                            .h_full()
                            .rounded_full()
                            .bg(t.primary)
                            .w(relative(self.value / 100.)),
                    ),
            )
    }
}
