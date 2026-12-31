use super::{button_group::joined, tabs::group_focus};
use crate::{Orientation, Theme, Toggle, ToggleSize, ToggleVariant};
use gpui::{App, Div, ElementId, Role, Stateful, Window, div, prelude::*, px};
use std::rc::Rc;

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
            spacing: 4.,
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
        div()
            .id(self.id.clone())
            .role(Role::Group)
            .flex()
            .when(self.variant == ToggleVariant::Segmented, |s| {
                s.p(px(2.)).rounded(px(Theme::RADIUS_LG)).bg(t.muted)
            })
            .child(ToggleButtons(self, t))
    }
}

#[derive(IntoElement)]
struct ToggleButtons(ToggleGroup, Theme);

impl RenderOnce for ToggleButtons {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self(group, theme) = self;
        let count = group.toggles.len();
        let enabled = group.toggles.iter().filter(|toggle| !toggle.disabled);
        let selected = enabled
            .clone()
            .position(|toggle| toggle.pressed)
            .unwrap_or(0);
        let stops = enabled.count();
        let handles = window.use_keyed_state(("toggle-group", stops), cx, |_, cx| {
            (0..stops)
                .map(|_| cx.focus_handle().tab_index(0))
                .collect::<Rc<[_]>>()
        });
        let handles = handles.read(cx);
        let current = handles
            .iter()
            .position(|h| h.is_focused(window))
            .unwrap_or(selected);
        let mut index = 0;
        div()
            .flex()
            .gap(px(group.spacing))
            .when(group.orientation == Orientation::Vertical, |s| s.flex_col())
            .children(group.toggles.into_iter().enumerate().map(|(i, toggle)| {
                let disabled = toggle.disabled;
                let mut item = toggle.size(group.size).variant(group.variant).render(theme);
                if !disabled {
                    item = group_focus(item, handles, index, index == current, group.orientation);
                    index += 1;
                }
                if group.spacing == 0. {
                    joined(item, group.orientation, i == 0, i + 1 == count)
                } else {
                    item
                }
            }))
    }
}
