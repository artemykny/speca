use super::select::{Kind, Picker};
use crate::Theme;
use gpui::{App, Div, Stateful, Window};

pub struct CommandStyle;
pub type Command = Picker<CommandStyle>;

impl Command {
    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.render_picker(Kind::Command, theme, window, cx)
    }
}
