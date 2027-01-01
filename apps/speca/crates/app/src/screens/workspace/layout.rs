use crate::WorkspaceScreen;
use crate::views::{
    agentic_chat::workspace,
    entity_view, left_sidebar, right_sidebar,
    window_layout::{self, Page, Pane},
};
use components::{Empty, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub(crate) fn render(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) -> AnyElement {
    workspace::mark_seen(g, cx);
    window_layout::render_with(Some(272.), pane, Some(workspace::overlay), cx)
}

fn pane(
    g: &WorkspaceScreen,
    pane: Pane,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let panel = match pane {
        Pane::Left { activity, path } => {
            left_sidebar::panel(g, activity, path, window_layout::open_file, window, cx)
        }
        Pane::Center(Page::Agent) => workspace::tab(cx),
        Pane::Center(Page::Propagation) => crate::views::propagation::render(g, window, cx),
        Pane::Center(Page::Review(path)) => {
            entity_view::comments::document(g, path, true, window, cx, |window, cx| {
                entity_view::refresh::review(
                    g,
                    path,
                    workspace::mode(g, cx).inset(g, cx),
                    window,
                    cx,
                )
            })
        }
        Pane::Center(Page::Entity(file)) => {
            entity_view::comments::document(g, file, false, window, cx, |window, cx| {
                entity_view::panel(
                    g,
                    file,
                    window_layout::open_file,
                    workspace::mode(g, cx).inset(g, cx),
                    window,
                    cx,
                )
            })
        }
        Pane::Center(Page::Empty(label)) => Empty::new(label.clone())
            .compact(true)
            .media(Icon::FileText.render(24., g.theme.muted_foreground))
            .render(g.theme)
            .size_full()
            .debug_selector(move || label.to_string())
            .into_any_element(),
        Pane::Right(path) => match path {
            Some(path) => right_sidebar::panel(g, path, window, cx),
            None => div().size_full().bg(g.theme.sidebar).into_any_element(),
        },
    };
    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .child(panel)
        .into_any_element()
}
