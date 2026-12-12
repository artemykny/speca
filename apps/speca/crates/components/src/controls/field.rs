use gpui::{
    AnyElement, Div, ElementId, FontWeight, Role, SharedString, Stateful, div, prelude::*, px,
};

use super::Label;
use crate::Theme;

pub struct Field {
    id: ElementId,
    label: Label,
    control: AnyElement,
    description: Option<SharedString>,
    errors: Vec<SharedString>,
    horizontal: bool,
}

impl Field {
    pub fn new(id: impl Into<ElementId>, label: Label, control: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            label,
            control: control.into_any_element(),
            description: None,
            errors: vec![],
            horizontal: false,
        }
    }

    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn error(mut self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        if !text.is_empty() && !self.errors.contains(&text) {
            self.errors.push(text);
        }
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        let invalid = !self.errors.is_empty();
        let multiple = self.errors.len() > 1;
        let has_help = self.description.is_some() || invalid;
        let label = self
            .label
            .render(theme)
            .line_height(px(19.25))
            .when(invalid, |s| s.text_color(theme.destructive));
        let help = div()
            .flex()
            .flex_col()
            .gap_3()
            .text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::NORMAL)
            .when_some(self.description, |s, text| {
                s.child(
                    div()
                        .when(invalid, |s| s.mt(px(-4.)))
                        .line_height(px(21.))
                        .text_color(theme.muted_foreground)
                        .child(text),
                )
            })
            .when(invalid, |s| {
                s.child(
                    div()
                        .id("errors")
                        .role(Role::Alert)
                        .text_color(theme.destructive)
                        .flex()
                        .flex_col()
                        .gap_1()
                        .children(self.errors.into_iter().map(|message| {
                            div().child(if multiple {
                                format!("• {message}")
                            } else {
                                message.to_string()
                            })
                        })),
                )
            });
        let base = div().id(self.id).role(Role::Group).w_full().flex().gap_3();
        if self.horizontal {
            base.items_start().child(self.control).child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap_1()
                    .child(label)
                    .when(has_help, |s| s.child(help)),
            )
        } else {
            base.flex_col()
                .child(label)
                .child(self.control)
                .when(has_help, |s| s.child(help))
        }
    }
}

pub struct FieldSet {
    legend: SharedString,
    fields: Vec<AnyElement>,
}

impl FieldSet {
    pub fn new(legend: impl Into<SharedString>) -> Self {
        Self {
            legend: legend.into(),
            fields: vec![],
        }
    }

    pub fn field(mut self, field: impl IntoElement) -> Self {
        self.fields.push(field.into_any_element());
        self
    }

    pub fn separator(mut self, text: impl Into<SharedString>, theme: Theme) -> Self {
        let rule = || div().h_px().bg(theme.border).flex_1();
        self.fields.push(
            div()
                .flex()
                .gap_2()
                .my(px(-8.))
                .h(px(20.))
                .text_size(px(14.))
                .line_height(px(20.))
                .items_center()
                .text_color(theme.muted_foreground)
                .child(rule())
                .child(text.into())
                .child(rule())
                .into_any_element(),
        );
        self
    }

    pub fn render(self, theme: Theme) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .text_color(theme.foreground)
            .child(
                div()
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.legend),
            )
            .child(div().flex().flex_col().gap_6().children(self.fields))
    }
}
