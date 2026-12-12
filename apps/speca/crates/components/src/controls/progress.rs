use crate::Theme;
use gpui::{
    Div, ElementId, FontFeatures, FontWeight, Role, SharedString, Stateful, div, prelude::*, px,
    relative,
};

pub struct Progress {
    id: ElementId,
    value: f32,
    label: Option<SharedString>,
    show_value: bool,
}

impl Progress {
    pub fn new(id: impl Into<ElementId>, percent: f32) -> Self {
        Self {
            id: id.into(),
            value: percent.clamp(0., 100.),
            label: None,
            show_value: false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn show_value(mut self, visible: bool) -> Self {
        self.show_value = visible;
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
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .when(self.show_value || self.label.is_some(), |s| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .text_color(t.foreground)
                        .child(div().font_weight(FontWeight::MEDIUM).children(self.label))
                        .when(self.show_value, |s| {
                            s.child(
                                div()
                                    .font_features(FontFeatures(vec![("tnum".into(), 1)].into()))
                                    .text_color(t.muted_foreground)
                                    .child(format!("{:.0}%", self.value)),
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
                    .bg(t.muted)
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
