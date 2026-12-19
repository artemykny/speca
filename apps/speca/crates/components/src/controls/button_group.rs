use crate::{Button, Orientation, Theme, UiText};
use gpui::{Div, ElementId, FontWeight, Role, SharedString, Stateful, div, prelude::*, px};

pub(super) fn joined(
    control: Stateful<Div>,
    orientation: Orientation,
    first: bool,
    last: bool,
) -> Stateful<Div> {
    let control = control.rounded_none();
    let radius = px(Theme::RADIUS_LG);
    match orientation {
        Orientation::Horizontal => control
            .when_else(first, |s| s.rounded_l(radius), |s| s.border_l_0())
            .when(last, |s| s.rounded_r(radius)),
        Orientation::Vertical => control
            .when_else(first, |s| s.rounded_t(radius), |s| s.border_t_0())
            .when(last, |s| s.rounded_b(radius)),
    }
}

type WrapButton<'a> = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div> + 'a>;

enum Entry<'a> {
    Action(Button, WrapButton<'a>),
    Text(SharedString),
    Control(Stateful<Div>),
    Separator,
}

pub struct ButtonGroup<'a> {
    id: ElementId,
    orientation: Orientation,
    entries: Vec<Entry<'a>>,
}

impl<'a> ButtonGroup<'a> {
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

    pub fn button(self, button: Button) -> Self {
        self.button_with(button, std::convert::identity)
    }

    /// Apply group styling to the button before wrapping it in a menu or other control.
    pub fn button_with(
        mut self,
        button: Button,
        wrap: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'a,
    ) -> Self {
        self.entries.push(Entry::Action(button, Box::new(wrap)));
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
                let first = i == 0;
                let last = i + 1 == len;
                let join = |control| joined(control, self.orientation, first, last);
                let control = match entry {
                    Entry::Action(button, wrap) => {
                        let button =
                            button.render_in_group(t, Some((self.orientation, first, last)));
                        return wrap(join(button)).into_any_element();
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
                        .when(vertical, |s| s.min_h(px(Theme::CONTROL_HEIGHT)))
                        .bg(t.muted)
                        .border_1()
                        .border_color(t.border)
                        .ui_text()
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
                join(control).into_any_element()
            }))
    }
}
