mod badge;
mod button;
mod checkbox;
mod switch;
mod tabs;

pub use badge::{Badge, BadgeVariant};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use checkbox::Checkbox;
pub use switch::{Switch, SwitchSize};
pub use tabs::{Tabs, TabsVariant};

use gpui::{
    App, BoxShadow, CursorStyle, Div, ElementId, Hsla, Role, Stateful, Window, div, prelude::*, px,
};

use crate::Theme;

type Listener<T> = dyn Fn(&T, &mut Window, &mut App);

fn interactive(id: ElementId, role: Role, theme: Theme, disabled: bool) -> Stateful<Div> {
    let base = div().id(id).role(role).flex().items_center().flex_none();
    if disabled {
        return base.opacity(0.5).cursor(CursorStyle::OperationNotAllowed);
    }

    base.tab_index(0)
        .cursor_pointer()
        .focus_visible(|s| {
            s.border_color(theme.ring).shadow(vec![
                BoxShadow::new(px(0.), px(0.), theme.ring.opacity(0.3)).spread_radius(px(3.)),
            ])
        })
        .active(|s| s.opacity(0.85))
}

fn destructive_fill(theme: Theme) -> Hsla {
    theme
        .destructive
        .opacity(if theme.dark { 0.2 } else { 0.1 })
}
