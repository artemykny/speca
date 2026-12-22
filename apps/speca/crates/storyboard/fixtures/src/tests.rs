mod agent;
mod branch;
mod chat;
mod entity_view;
mod fields;
mod go;
mod inspector;
mod plan_review;
mod right_sidebar;
mod sidebar;
mod window_layout;
mod workspace;

use crate::examples::View;
use app::WorkspaceScreen;
use components::Theme;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};

pub(crate) fn open(
    cx: &mut TestAppContext,
    view: View,
) -> (Entity<WorkspaceScreen>, &mut VisualTestContext) {
    let (root, cx) = cx.add_window_view(|window, cx| {
        let app = view.build(Theme::from_appearance(window.appearance()), cx);
        app.bind_window(window, cx);
        app
    });
    cx.simulate_keystrokes("shift-tab");
    (root, cx)
}

pub(crate) fn click(cx: &mut VisualTestContext, label: &'static str) {
    let target = cx.debug_bounds(label).expect(label).center();
    cx.simulate_click(target, gpui::Modifiers::none());
}

pub(crate) fn reset(app: &mut WorkspaceScreen, view: View, cx: &mut Context<WorkspaceScreen>) {
    let mut next = view.build(app.theme, cx);
    next.focus = app.focus.clone();
    *app = next;
    cx.notify();
}
