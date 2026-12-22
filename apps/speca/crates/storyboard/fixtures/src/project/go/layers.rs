use super::{
    Name,
    structured::{Code, Peek},
    view::column,
};
use app::{
    WorkspaceScreen,
    entities::file_name,
    models::inspector::Group,
    views::{
        entity_view::{inline_description, plain_text},
        window_layout::open_file,
    },
};
use components::{Button, ButtonSize, Icon, Tabs, UiText};
use gpui::{Context, Div, Entity, FontWeight, Role, Window, div, prelude::*, px};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Layer {
    #[default]
    Briefs,
    Structure,
    Logic,
}

#[derive(Default)]
struct Layers {
    default: Layer,
    rows: HashMap<Name, Layer>,
    hidden: HashSet<Name>,
}

impl Layers {
    fn level(&self, path: Name) -> Layer {
        self.rows.get(path).copied().unwrap_or(self.default)
    }
}

pub(super) fn render(
    g: &WorkspaceScreen,
    package: Name,
    files: &[Name],
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let state = g
        .session()
        .editor
        .update(cx, |editor, cx| editor.view_state::<Layers>(package, cx));
    let active = state.read(cx).default;
    let catalog = &g.sidebar.catalog;
    let groups = files
        .iter()
        .map(|&file| {
            let children = catalog
                .entries
                .iter()
                .copied()
                .filter(|&p| catalog.parent(p) == Some(file))
                .collect::<Vec<_>>();
            (file, children)
        })
        .collect::<Vec<_>>();
    let count = groups.iter().map(|(_, rows)| rows.len()).sum::<usize>();
    let controls = state.clone();
    let mut list = column().gap(px(12.)).child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Entities"))
            .child(
                div()
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child(count.to_string()),
            )
            .child(div().flex_1())
            .child(
                Tabs::new(
                    "go-layers",
                    &["Briefs", "Structure", "Logic"],
                    active as usize,
                )
                .on_select(cx.listener(move |_, index: &usize, _, cx| {
                    controls.update(cx, |state, _| {
                        state.default = [Layer::Briefs, Layer::Structure, Layer::Logic][*index];
                        state.rows.clear();
                        state.hidden.clear();
                    });
                    cx.notify();
                }))
                .render(t)
                .aria_label("Package detail")
                .debug_selector(|| "go-layers".into()),
            ),
    );
    for (file, rows) in groups {
        let hidden = state.read(cx).hidden.contains(file);
        let toggle = state.clone();
        let intent = g
            .session()
            .inspector
            .read(cx)
            .value(file, Group::Brief, "Intent")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let heading = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .py(px(8.))
            .border_t_1()
            .border_color(t.border)
            .child(
                Button::icon_action(
                    ("toggle".into(), file),
                    format!("Toggle {}", file_name(file)),
                    if hidden {
                        Icon::ChevronRight
                    } else {
                        Icon::ChevronDown
                    }
                    .render(14., t.muted_foreground),
                )
                .size(ButtonSize::IconExtraSmall)
                .on_click(cx.listener(move |_, _, _, cx| {
                    toggle.update(cx, |state, _| {
                        if !state.hidden.remove(file) {
                            state.hidden.insert(file);
                        }
                    });
                    cx.notify();
                }))
                .render(t)
                .debug_selector(move || format!("go-group-{file}"))
                .aria_expanded(!hidden),
            )
            .child(
                div()
                    .id(file)
                    .role(Role::Link)
                    .tab_index(0)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .flex_1()
                    .min_w_0()
                    .text_color(t.foreground)
                    .hover(|s| s.text_color(t.blue()))
                    .rounded(px(4.))
                    .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
                    .debug_selector(move || format!("go-link-Source files-{file}"))
                    .on_click(cx.listener(move |g, _, _, cx| open_file(g, file, cx)))
                    .child(Icon::File.render(15., t.blue()))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(file_name(file)),
                            )
                            .child(
                                div()
                                    .meta_text()
                                    .text_color(t.muted_foreground)
                                    .child(plain_text(intent)),
                            ),
                    )
                    .child(Icon::ArrowSquareOut.render(14., t.muted_foreground)),
            );
        let mut group = column().child(heading);
        if !hidden {
            let code = rows
                .iter()
                .any(|&p| state.read(cx).level(p) != Layer::Briefs)
                .then(|| Code::load(g, file, window, cx));
            for path in rows {
                let item = window.with_element_namespace(("peek".into(), path), |window| {
                    row(g, path, &state, code.as_ref(), window, cx)
                });
                group = group.child(column().id(("entity-row".into(), path)).child(item));
            }
        }
        list = list.child(group);
    }
    list
}

fn row(
    g: &WorkspaceScreen,
    path: Name,
    state: &Entity<Layers>,
    code: Option<&Code>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let level = state.read(cx).level(path);
    let open = level != Layer::Briefs;
    let logic = level == Layer::Logic;
    let catalog = &g.sidebar.catalog;
    let kind = catalog.kind(path);
    let (icon, color) = catalog.icon(kind, t);
    let callable = g
        .session()
        .inspector
        .read(cx)
        .value(path, Group::Content, "Body")
        .is_some();
    let toggle = state.clone();
    let button = div()
        .id("expand")
        .tab_index(0)
        .role(Role::Button)
        .aria_expanded(open)
        .aria_label(format!("Toggle {}", file_name(path)))
        .cursor_pointer()
        .flex()
        .flex_1()
        .min_w_0()
        .gap(px(7.))
        .items_center()
        .rounded(px(4.))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
        .hover(|s| s.text_color(t.blue()))
        .debug_selector(move || format!("go-peek-{path}"))
        .on_click(cx.listener(move |_, _, _, cx| {
            toggle.update(cx, |state, _| {
                let next = if open {
                    Layer::Briefs
                } else if state.default == Layer::Logic {
                    Layer::Logic
                } else {
                    Layer::Structure
                };
                state.rows.insert(path, next);
            });
            cx.notify();
        }))
        .child(
            if open {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            }
            .render(12., t.muted_foreground),
        )
        .child(icon.render(14., color))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(file_name(path)),
        )
        .child(
            div()
                .meta_text()
                .text_color(t.muted_foreground)
                .child(kind.strip_prefix("Go ").unwrap_or(kind)),
        );
    let name = div()
        .flex()
        .items_center()
        .gap(px(5.))
        .min_h(px(24.))
        .child(button)
        .child(
            Button::icon_action(
                "open",
                format!("Open {} in a tab", file_name(path)),
                Icon::ArrowSquareOut.render(13., t.muted_foreground),
            )
            .size(ButtonSize::IconExtraSmall)
            .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)))
            .render(t)
            .debug_selector(move || format!("go-open-{path}")),
        );
    let brief = inline_description(g, path, super::super::fields::INTENT, window, cx);
    let mut row = column()
        .ml(px(14.))
        .py(px(4.))
        .pl(px(10.))
        .pr(px(2.))
        .border_l_1()
        .border_color(if open {
            t.blue().opacity(0.65)
        } else {
            t.border.opacity(0.8)
        })
        .child(name)
        .child(div().ml(px(35.)).min_w_0().child(brief));
    if open {
        let toggle = callable.then(|| {
            let state = state.clone();
            let action = if logic {
                "Collapse body"
            } else {
                "Expand body"
            };
            Button::icon_action(
                "body-toggle",
                format!("{action} of {}", file_name(path)),
                if logic {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                }
                .render(13., t.muted_foreground),
            )
            .size(ButtonSize::IconExtraSmall)
            .on_click(cx.listener(move |_, _, _, cx| {
                state.update(cx, |layers, _| {
                    layers.rows.insert(
                        path,
                        if logic {
                            Layer::Structure
                        } else {
                            Layer::Logic
                        },
                    );
                });
                cx.notify();
            }))
            .render(t)
            .size(px(19.))
            .aria_expanded(logic)
            .debug_selector(move || format!("go-logic-{path}"))
        });
        let source = code
            .unwrap()
            .render(g, path, Some(Peek { logic, toggle }), window, cx)
            .debug_selector(move || format!("go-detail-{path}"));
        row = row.child(div().py(px(7.)).child(source));
    }
    row
}
