use super::{Name, sidebar, source, view::links};
use app::{WorkspaceScreen, views::window_layout::open_result};
use components::{Button, ButtonVariant, Icon};
use gpui::{Context, Div, Window, prelude::*};

pub(super) fn actions(
    g: &WorkspaceScreen,
    path: Name,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let kind = catalog.kind(path);
    let operations = if catalog.document(path).external_source.is_some() {
        &["find_usages"][..]
    } else {
        catalog.custom_type(kind).unwrap().operations
    };
    let mut buttons = vec![];
    for &op in operations {
        let action = match op {
            "find_usages" | "implementations" => {
                let implementations = op == "implementations";
                let (title, label, icon) = if implementations {
                    ("Implementations", "Implementations", Icon::Layers)
                } else {
                    ("Usages", "Find usages", Icon::Search)
                };
                Button::new(op, label)
                    .icon(icon)
                    .on_click(cx.listener(move |g, _, _, cx| {
                        let entries = sidebar::references(
                            g.session().inspector.read(cx),
                            path,
                            implementations,
                        );
                        open_result(
                            g,
                            path,
                            title,
                            move |g, _, _, cx| links(title, &entries, g, cx).into_any_element(),
                            cx,
                        );
                    }))
            }
            "format" if g.can_edit(path, cx) => Button::new(op, "Format").icon(Icon::TextAlignLeft),
            _ => continue,
        };
        buttons.push((op, action.variant(ButtonVariant::Outline)));
    }
    let copy = (!matches!(kind, "Go module" | "Go package")).then(|| {
        let text = source::source(g.session().inspector.read(cx), source::file(path));
        text[source::range(path, text)].to_owned()
    });
    app::views::source::actions(buttons, copy, t, window, cx)
}
