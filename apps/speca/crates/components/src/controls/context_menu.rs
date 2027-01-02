use gpui::{App, Div, ElementId, FocusHandle, Stateful, Window};

use super::dropdown_menu::Mode;
use crate::{DropdownMenu, DropdownMenuSize, MenuItem, Theme};

pub struct ContextMenu(DropdownMenu);

impl ContextMenu {
    pub fn new(
        id: impl Into<ElementId>,
        trigger: Stateful<Div>,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        Self(DropdownMenu::new(id, trigger, items))
    }

    pub fn size(mut self, size: DropdownMenuSize) -> Self {
        self.0 = self.0.size(size);
        self
    }

    pub fn focus_handle(mut self, handle: &FocusHandle) -> Self {
        self.0.trigger_focus = Some(handle.clone());
        self
    }

    pub fn pinned(self, pinned: bool) -> Self {
        Self(self.0.pinned(pinned))
    }

    pub fn on_select(self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_select(handler))
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.0.render_mode(Mode::Context, theme, window, cx)
    }
}
