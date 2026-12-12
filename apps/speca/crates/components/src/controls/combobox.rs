use super::select::{Kind, Picker};
use crate::Theme;
use gpui::{App, Div, Stateful, Window};
use std::rc::Rc;

pub struct ComboboxStyle;
pub type Combobox = Picker<ComboboxStyle>;

impl Combobox {
    pub fn on_clear(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(handler));
        self
    }

    /// Show multiple selections as removable chips. Selecting a chip emits its option index.
    pub fn chips(mut self, values: impl IntoIterator<Item = usize>) -> Self {
        self.set_chips(values);
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.render_picker(Kind::Combo, theme, window, cx)
    }
}
