use gpui::{App, Div, ElementId, Stateful, Window};

use super::dropdown_menu::Mode;
use crate::{DropdownMenu, MenuItem, OverlayAlign, OverlaySide, Placement, Theme};

pub struct NavigationMenu(DropdownMenu);

impl NavigationMenu {
    pub fn new(id: impl Into<ElementId>, items: impl IntoIterator<Item = MenuItem>) -> Self {
        Self(DropdownMenu::bar(id, items).placement(Placement {
            side: OverlaySide::Bottom,
            align: OverlayAlign::Start,
            offset: 8.,
            align_offset: 0.,
        }))
    }

    pub fn pinned(self, pinned: bool) -> Self {
        Self(self.0.pinned(pinned))
    }

    pub fn on_select(self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_select(handler))
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.0.render_mode(Mode::Navigation, theme, window, cx)
    }
}
