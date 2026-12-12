use super::select::{Kind, Picker};
use crate::Theme;
use gpui::{App, Div, Stateful, Window};

pub struct NativeSelectStyle;
pub type NativeSelect = Picker<NativeSelectStyle>;

impl NativeSelect {
    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.render_picker(Kind::Native, theme, window, cx)
    }
}
