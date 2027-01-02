mod agent;
mod branch;
mod chat;
mod child_actions;
mod entity_search;
mod entity_types;
mod entity_view;
mod fields;
mod go;
mod inspector;
mod propagation;
mod refresh;
mod right_sidebar;
mod sidebar;
mod unsaved;
mod window_layout;
mod workspace;

use crate::setup::Fixture;
use app::WorkspaceScreen;
use components::Theme;
use gpui::{Context, Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};

pub(crate) fn open(
    cx: &mut TestAppContext,
    fixture: Fixture,
) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (root, cx) = cx.add_window_view(|window, cx| {
        let app = fixture.build(Theme::from_appearance(window.appearance()), cx);
        app.bind_window(window, cx);
        app
    });
    cx.simulate_keystrokes("shift-tab");
    (root, cx)
}

pub(crate) fn click(cx: &mut VisualTestContext, label: &'static str) {
    let target = cx.debug_bounds(label).expect(label).center();
    cx.simulate_click(target, Modifiers::none());
}

fn save_current_file(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-s"
    } else {
        "ctrl-s"
    });
}

fn menu_for(cx: &mut VisualTestContext, selector: &'static str) {
    let position = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_mouse_down(position, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(position, MouseButton::Right, Modifiers::none());
    assert!(cx.debug_bounds("menu-0").is_some());
}

pub(crate) fn reset(
    app: &mut WorkspaceScreen,
    fixture: Fixture,
    cx: &mut Context<WorkspaceScreen>,
) {
    let mut next = fixture.build(app.theme, cx);
    next.focus = app.focus.clone();
    *app = next;
    cx.notify();
}
