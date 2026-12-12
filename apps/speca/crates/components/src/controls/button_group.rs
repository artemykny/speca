use crate::{Button, Orientation, Theme};
use gpui::{Div, ElementId, FontWeight, Role, SharedString, Stateful, div, prelude::*, px};

pub(super) fn joined(
    control: Stateful<Div>,
    orientation: Orientation,
    first: bool,
    last: bool,
) -> Stateful<Div> {
    let control = control.rounded_none();
    match orientation {
        Orientation::Horizontal => control
            .when_else(first, |s| s.rounded_l(px(8.)), |s| s.border_l_0())
            .when(last, |s| s.rounded_r(px(8.))),
        Orientation::Vertical => control
            .when_else(first, |s| s.rounded_t(px(8.)), |s| s.border_t_0())
            .when(last, |s| s.rounded_b(px(8.))),
    }
}

enum Entry {
    Action(Button),
    Text(SharedString),
    Control(Stateful<Div>),
    Separator,
}

pub struct ButtonGroup {
    id: ElementId,
    orientation: Orientation,
    entries: Vec<Entry>,
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: Orientation::Horizontal,
            entries: vec![],
        }
    }

    pub fn orientation(mut self, value: Orientation) -> Self {
        self.orientation = value;
        self
    }

    pub fn button(mut self, button: Button) -> Self {
        self.entries.push(Entry::Action(button));
        self
    }

    pub fn text(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Text(label.into()));
        self
    }

    pub fn control(mut self, control: Stateful<Div>) -> Self {
        self.entries.push(Entry::Control(control));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        let len = self.entries.len();
        let vertical = self.orientation == Orientation::Vertical;
        div()
            .id(self.id)
            .role(Role::Group)
            .flex()
            .when(vertical, |s| s.flex_col())
            .children(self.entries.into_iter().enumerate().map(|(i, entry)| {
                let control = match entry {
                    Entry::Action(button) => {
                        button.render_in_group(t, Some((self.orientation, i == 0, i + 1 == len)))
                    }
                    Entry::Control(control) => control,
                    Entry::Text(label) => div()
                        .id(i)
                        .role(Role::Status)
                        .aria_label(label.clone())
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(10.))
                        .when(vertical, |s| s.py_2())
                        .bg(t.muted)
                        .border_1()
                        .border_color(t.border)
                        .text_size(px(14.))
                        .text_color(t.foreground)
                        .font_weight(FontWeight::MEDIUM)
                        .child(label),
                    Entry::Separator => {
                        return div()
                            .bg(t.input)
                            .self_stretch()
                            .when_else(vertical, |s| s.h_px().mx_px(), |s| s.w_px().my_px())
                            .into_any_element();
                    }
                };
                joined(control, self.orientation, i == 0, i + 1 == len).into_any_element()
            }))
    }
}
