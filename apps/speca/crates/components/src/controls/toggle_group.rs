use super::button_group::joined;
use crate::{Orientation, Theme, Toggle, ToggleSize, ToggleVariant};
use gpui::{Div, ElementId, Role, Stateful, div, prelude::*, px};

pub struct ToggleGroup {
    id: ElementId,
    toggles: Vec<Toggle>,
    spacing: f32,
    orientation: Orientation,
    size: ToggleSize,
    variant: ToggleVariant,
}

impl ToggleGroup {
    pub fn new(id: impl Into<ElementId>, toggles: impl IntoIterator<Item = Toggle>) -> Self {
        Self {
            id: id.into(),
            toggles: toggles.into_iter().collect(),
            spacing: 8.,
            orientation: Orientation::Horizontal,
            size: ToggleSize::Default,
            variant: ToggleVariant::Default,
        }
    }

    pub fn spacing(mut self, pixels: f32) -> Self {
        self.spacing = pixels.max(0.);
        self
    }

    pub fn size(mut self, value: ToggleSize) -> Self {
        self.size = value;
        self
    }

    pub fn variant(mut self, value: ToggleVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn orientation(mut self, value: Orientation) -> Self {
        self.orientation = value;
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        let count = self.toggles.len();
        div()
            .id(self.id)
            .role(Role::Group)
            .flex()
            .gap(px(self.spacing))
            .when(self.orientation == Orientation::Vertical, |s| s.flex_col())
            .children(self.toggles.into_iter().enumerate().map(|(i, toggle)| {
                let item = toggle.size(self.size).variant(self.variant).render(t);
                if self.spacing == 0. {
                    joined(item.px_2(), self.orientation, i == 0, i + 1 == count)
                } else {
                    item
                }
            }))
    }
}
