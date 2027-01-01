use super::{Name, Phase, WorkspaceScreen, line};
use components::{
    Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuSize, Icon, MenuItem,
};
use gpui::{Context, Div, ScrollHandle, Window, prelude::*};

pub(super) fn picker(
    g: &WorkspaceScreen,
    name: Name,
    scroll: &ScrollHandle,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<Div> {
    let r = &g.session().inspector.read(cx).refreshes[name];
    let latest = r.revisions.len();
    if latest == 0 || !matches!(r.phase, Phase::Review | Phase::Approved | Phase::Conflict) {
        return None;
    }
    let selected = r.selected_revision.unwrap_or(latest);
    let t = g.theme;
    let label = format!("Revision {} of {}", selected + 1, latest + 1);
    let trigger = Button::new("revision-picker", label.clone())
        .size(ButtonSize::ExtraSmall)
        .variant(ButtonVariant::Ghost)
        .popup_trigger()
        .render(t)
        .aria_label(label)
        .debug_selector(|| "revision-picker".into())
        .text_color(t.muted_foreground)
        .child(Icon::ChevronDown.render(13., t.muted_foreground));
    let items = (0..=latest).rev().map(|index| {
        let label = if index == latest {
            format!("Revision {} · Latest", index + 1)
        } else {
            format!("Revision {}", index + 1)
        };
        let item = MenuItem::new(index, label);
        if index == selected {
            item.icon(Icon::CheckRegular)
        } else {
            item.inset(true)
        }
    });
    let scroll = scroll.clone();
    Some(
        line().child(
            DropdownMenu::new("revisions", trigger, items)
                .size(DropdownMenuSize::Small)
                .on_select(cx.listener(move |g, index: &usize, _, cx| {
                    g.session().inspector.update(cx, |model, _| {
                        let r = model.refreshes.get_mut(name).unwrap();
                        r.selected_revision = (*index < r.revisions.len()).then_some(*index);
                    });
                    scroll.set_offset(Default::default());
                    cx.notify();
                }))
                .render(t, window, cx),
        ),
    )
}
