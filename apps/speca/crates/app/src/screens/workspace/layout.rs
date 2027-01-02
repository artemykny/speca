use crate::WorkspaceScreen;
use crate::views::{
    agentic_chat::workspace,
    entity_search, entity_view, left_sidebar, right_sidebar,
    window_layout::{self, LEFT, Page, RIGHT, Resize, WindowLayout},
};
use components::{Empty, Icon};
use gpui::{AnyElement, Context, Window, container_query, div, prelude::*};

pub(crate) fn render(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) -> AnyElement {
    workspace::mark_seen(g, cx);
    let root = cx.entity();
    container_query(move |size, window, cx| {
        root.update(cx, |g, cx| {
            let width = f32::from(size.width);
            g.compact = WindowLayout::compact(width);
            let path = window_layout::active_path(g, cx);
            let content = document(g, window, cx);
            let mut layout = window_layout::workspace(g, content, cx);
            if g.expanded(LEFT, true) {
                let panel = left_sidebar::panel(g, g.activity, path, window, cx);
                layout.sidebar = Some((g.activity, panel));
            }
            if g.expanded(RIGHT, true) && layout.allows_inspector(width) {
                layout.inspector = Some(match path {
                    Some(path) => right_sidebar::panel(g, path, window, cx),
                    None => div().size_full().bg(g.theme.sidebar).into_any_element(),
                });
            }
            let resize = cx.listener(|g, resize: &Resize, _, cx| {
                match *resize {
                    Resize::Left(width) => g.left_width = Some(width),
                    Resize::Right(width) => g.right_width = Some(width),
                }
                cx.notify();
            });
            let (body, document) = layout.render(width, g.theme, resize, window, cx);
            body.relative()
                .children(workspace::overlay(g, size, document, cx))
                .children(entity_search::popup(g, size, window, cx))
        })
    })
    .into_any_element()
}

fn document(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    match window_layout::active_page(g, cx) {
        Page::Agent => workspace::tab(cx),
        Page::Propagation => crate::views::propagation::render(g, window, cx),
        Page::Review(path) => {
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
        Page::Entity(file) => {
            entity_view::comments::document(g, file, false, window, cx, |window, cx| {
                entity_view::panel(g, file, workspace::mode(g, cx).inset(g, cx), window, cx)
            })
        }
        Page::Empty(label) => Empty::new(label.clone())
            .compact(true)
            .media(Icon::FileText.render(24., g.theme.muted_foreground))
            .render(g.theme)
            .size_full()
            .debug_selector(move || label.to_string())
            .into_any_element(),
    }
}
