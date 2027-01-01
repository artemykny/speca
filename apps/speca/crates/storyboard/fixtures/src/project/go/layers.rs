mod review;
pub(super) use review::render as review;

use super::{
    Name,
    structured::{Code, FONT, Peek},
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
use components::{Button, ButtonSize, Icon, Input, InputGroup, InputSize, Tabs, Theme, UiText};
use gpui::{Context, Div, Entity, FontWeight, Role, Stateful, Window, div, prelude::*, px};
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
    query: String,
    hidden_matches: HashSet<Name>,
    source: HashSet<Name>,
    show_unchanged: bool,
}

impl Layers {
    fn level(&self, path: Name) -> Layer {
        self.rows.get(path).copied().unwrap_or(self.default)
    }

    fn filter(&mut self, query: &str) {
        self.query = query.to_owned();
        self.hidden_matches.clear();
        self.source.clear();
    }

    // Searching reveals matches without disturbing the file folds in the package.
    fn folds(&mut self) -> &mut HashSet<Name> {
        if self.query.trim().is_empty() {
            &mut self.hidden
        } else {
            &mut self.hidden_matches
        }
    }
}

fn toolbar(
    state: &Entity<Layers>,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let active = state.read(cx).default;
    let controls = state.clone();
    let tabs = Tabs::new(
        "go-layers",
        &["Briefs", "Structure", "Logic"],
        active as usize,
    )
    .on_select(cx.listener(move |_, index: &usize, _, cx| {
        controls.update(cx, |state, _| {
            state.default = [Layer::Briefs, Layer::Structure, Layer::Logic][*index];
            state.rows.clear();
            state.source.clear();
            state.folds().clear();
        });
        cx.notify();
    }))
    .render(t)
    .aria_label("Package detail")
    .debug_selector(|| "go-layers".into());

    let query = state.read(cx).query.clone();
    let input = state.clone();
    let clear = state.clone();
    let escape = state.clone();
    let mut filter = InputGroup::new(
        "go-filter",
        Input::new("filter-text", query.clone())
            .size(InputSize::Small)
            .placeholder("Filter files or entities")
            .on_change(cx.listener(move |_, value: &String, _, cx| {
                input.update(cx, |s, _| s.filter(value));
                cx.notify();
            })),
    )
    .inline_start(Icon::Search.render(14., t.muted_foreground))
    .editor_style(|s| {
        s.meta_text()
            .aria_label("Filter files or entities")
            .debug_selector(|| "go-filter".into())
    });
    if !query.is_empty() {
        filter = filter.inline_end(
            Button::icon_action(
                "clear",
                "Clear filter",
                Icon::Close.render(12., t.muted_foreground),
            )
            .size(ButtonSize::IconExtraSmall)
            .on_click(cx.listener(move |_, _, _, cx| {
                clear.update(cx, |s, _| s.filter(""));
                cx.notify();
            }))
            .render(t)
            .size(px(18.))
            .debug_selector(|| "go-filter-clear".into()),
        );
    }
    let filter = filter
        .render(t, window, cx)
        .border_color(t.border)
        .on_key_down(cx.listener(move |_, event: &gpui::KeyDownEvent, _, cx| {
            if event.keystroke.key == "escape" && !escape.read(cx).query.is_empty() {
                escape.update(cx, |s, _| s.filter(""));
                cx.stop_propagation();
                cx.notify();
            }
        }));
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(tabs)
        .child(div().w(px(200.)).max_w_full().child(filter))
}

fn stats(count: usize, files: usize) -> String {
    format!(
        "{count} {} in {files} {}",
        if count == 1 { "entity" } else { "entities" },
        if files == 1 { "file" } else { "files" }
    )
}

fn no_matches(t: Theme) -> Div {
    div()
        .py(px(26.))
        .text_center()
        .text_color(t.muted_foreground)
        .debug_selector(|| "go-no-matches".into())
        .child("No matching files or entities")
}

pub(super) fn render(
    g: &WorkspaceScreen,
    package: Name,
    heading: Div,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let state = g
        .session()
        .editor
        .update(cx, |editor, cx| editor.view_state::<Layers>(package, cx));
    let catalog = &g.sidebar.catalog;
    let query = state.read(cx).query.trim().to_lowercase();
    let matches = |label: &str| label.to_lowercase().contains(&query);
    let groups = catalog
        .members(package, "Files")
        .filter_map(|file| {
            let all = query.is_empty() || matches(file_name(file));
            let rows = catalog
                .children(file)
                .filter(|&p| all || matches(file_name(p)) || matches(catalog.kind(p)))
                .collect::<Vec<_>>();
            (all || !rows.is_empty()).then_some((file, rows))
        })
        .collect::<Vec<_>>();
    let files = groups.len();
    let count = groups.iter().map(|(_, rows)| rows.len()).sum::<usize>();
    let stats = stats(count, files);
    let heading = column().gap(px(3.)).child(heading).child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .text_color(t.muted_foreground)
            .child(
                super::view::text(g.session().inspector.read(cx), package, "Documentation")
                    .to_owned(),
            )
            .child(div().ml_auto().meta_text().child(stats)),
    );
    let mut list = column()
        .gap(px(12.))
        .child(heading)
        .child(toolbar(&state, t, window, cx));
    if groups.is_empty() {
        return list.child(no_matches(t));
    }
    for (file, rows) in groups {
        let hidden = if query.is_empty() {
            state.read(cx).hidden.contains(file)
        } else {
            state.read(cx).hidden_matches.contains(file)
        };
        let mut group = column().child(file_header(g, file, hidden, &state, None, cx));
        if !hidden {
            let code = rows
                .iter()
                .any(|&p| state.read(cx).level(p) != Layer::Briefs)
                .then(|| Code::load(g, file, window, cx));
            let mut items = column().pt(px(4.));
            for path in rows {
                let item = window.with_element_namespace(("peek".into(), path), |window| {
                    row(g, path, &state, code.as_ref(), window, cx)
                });
                items = items.child(column().id(("entity-row".into(), path)).child(item));
            }
            group = group.child(items);
        }
        list = list.child(group);
    }
    list
}

fn file_header(
    g: &WorkspaceScreen,
    file: Name,
    hidden: bool,
    state: &Entity<Layers>,
    review: Option<(&str, review::Change)>,
    cx: &Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let toggle = state.clone();
    let intent = review.map(|(intent, _)| intent).unwrap_or_else(|| {
        g.session()
            .inspector
            .read(cx)
            .value(file, Group::Brief, "Intent")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
    });
    let caret = Button::icon_action(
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
            let folds = state.folds();
            if !folds.remove(file) {
                folds.insert(file);
            }
        });
        cx.notify();
    }))
    .render(t)
    .debug_selector(move || format!("go-group-{file}"))
    .aria_expanded(!hidden);

    let is_review = review.is_some();
    let raw = state.read(cx).source.contains(file);
    let toggle = state.clone();
    let file_link = div()
        .id(file)
        .role(Role::Link)
        .tab_index(0)
        .cursor_pointer()
        .aria_label(if is_review {
            format!(
                "{} source of {}",
                if raw { "Hide" } else { "Show" },
                file_name(file)
            )
        } else {
            format!("Open {}", file_name(file))
        })
        .when(is_review, |s| s.aria_expanded(raw).role(Role::Button))
        .flex()
        .items_center()
        .gap(px(7.))
        .flex_1()
        .min_w_0()
        .hover(|s| s.text_color(t.blue()))
        .rounded(px(4.))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
        .debug_selector(move || format!("go-link-Source files-{file}"))
        .on_click(cx.listener(move |g, _, _, cx| {
            if is_review {
                toggle.update(cx, |s, _| {
                    s.folds().remove(file);
                    if !s.source.remove(file) {
                        s.source.insert(file);
                    }
                });
                cx.notify();
            } else {
                open_file(g, file, cx)
            }
        }))
        .child(Icon::File.render(15., t.blue()))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .flex_1()
                .min_w_0()
                .gap_x(px(14.))
                .gap_y(px(2.))
                .child(
                    div()
                        .w(px(118.))
                        .max_w_full()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(file_name(file)),
                )
                .child(
                    div()
                        .flex_grow(1.)
                        .flex_basis(px(345.))
                        .min_w_0()
                        .meta_text()
                        .text_color(t.muted_foreground)
                        .child(plain_text(intent)),
                ),
        )
        .children(review.and_then(|(_, change)| change.label(t)))
        .child(
            if is_review {
                Icon::GitDiff
            } else {
                Icon::ArrowSquareOut
            }
            .render(14., if raw { t.blue() } else { t.muted_foreground }),
        );
    div()
        .flex()
        .items_center()
        .pl(px(4.))
        .pr(px(10.))
        .py(px(5.))
        .rounded(px(Theme::RADIUS_MD))
        .bg(t.muted)
        .child(caret)
        .child(file_link)
}

// Reveal secondary controls for the active row without shifting the code.
fn on_row_hover(button: Stateful<Div>, t: Theme) -> Stateful<Div> {
    button
        .opacity(0.)
        .group_hover("go-row", |s| s.opacity(1.))
        .focus_visible(|s| s.opacity(1.).shadow(vec![t.focus_ring(0.5)]))
}

fn expand_button(
    path: Name,
    kind: Name,
    state: &Entity<Layers>,
    logic: bool,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let name = file_name(path);
    let open = state.read(cx).level(path) != Layer::Briefs;
    let toggle = state.clone();
    let action = if open { "Collapse" } else { "Expand" };
    div()
        .id("expand")
        .tab_index(0)
        .role(Role::Button)
        .aria_expanded(open)
        .aria_label(format!("{action} {kind} {name}"))
        .cursor_pointer()
        .flex()
        .items_center()
        .min_w_0()
        .rounded(px(4.))
        .min_h(px(22.))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
        .hover(|s| s.text_color(t.blue()).bg(t.accent))
        .debug_selector(move || format!("go-peek-{path}"))
        .on_click(cx.listener(move |_, _, _, cx| {
            toggle.update(cx, |state, _| {
                let next = if open {
                    Layer::Briefs
                } else if logic || state.default == Layer::Logic {
                    Layer::Logic
                } else {
                    Layer::Structure
                };
                state.rows.insert(path, next);
            });
            cx.notify();
        }))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(28.))
                .flex_none()
                .child(
                    if open {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    }
                    .render(13., t.muted_foreground),
                ),
        )
}

fn overview(
    button: Stateful<Div>,
    icon: Icon,
    name: Name,
    brief: impl IntoElement,
    t: Theme,
) -> Div {
    let tint = match icon {
        Icon::Code => t.chart[3],
        Icon::CheckCircle | Icon::Lightning | Icon::ChartBar => t.chart[2],
        Icon::Tag => t.chart[4],
        _ => t.blue(),
    };
    let symbol = button.ml(px(-45.)).child(icon.render(15., tint)).child(
        div()
            .ml(px(7.))
            .font_family(FONT)
            .truncate()
            .child(components::selection::text(name)),
    );
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .items_center()
        .pl(px(45.))
        .child(symbol.w(px(276.)).max_w_full())
        .child(
            div()
                .flex_grow(1.)
                .flex_basis(px(310.))
                .min_w_0()
                .child(brief),
        )
}

fn body_toggle(
    path: Name,
    state: &Entity<Layers>,
    logic: bool,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let name = file_name(path);
    let state = state.clone();
    let action = if logic {
        "Collapse body"
    } else {
        "Expand body"
    };
    Button::icon_action(
        "body-toggle",
        format!("{action} of {name}"),
        if logic {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        }
        .render(14., t.muted_foreground),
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
    .size(px(20.))
    .aria_expanded(logic)
    .debug_selector(move || format!("go-logic-{path}"))
}

fn row_surface(peek: bool, open: bool, t: Theme) -> Div {
    column()
        .group("go-row")
        .rounded(px(Theme::RADIUS_MD))
        .hover(|s| s.bg(t.muted.opacity(0.6)))
        .when(peek && open, |s| s.bg(t.selection_fill().opacity(0.35)))
}

fn comment(button: Stateful<Div>, brief: impl IntoElement, peek: bool, t: Theme) -> Div {
    let collapse = if peek {
        button
    } else {
        on_row_hover(button, t)
    };
    div()
        .flex()
        .items_center()
        .pr(px(5.))
        .items_start()
        .child(collapse)
        .child(
            div()
                .ml(px(22.))
                .font_family(FONT)
                .line_height(px(22.))
                .text_color(t.chart[2])
                .child("//"),
        )
        .child(div().flex_1().min_w_0().child(brief))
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
    let peek = level != state.read(cx).default;
    let kind = g.sidebar.catalog.kind(path);
    let name = file_name(path);
    let button = expand_button(path, kind, state, false, t, cx);
    let open_tab = Button::icon_action(
        "open",
        format!("Open {name} in a tab"),
        Icon::ArrowSquareOut.render(14., t.muted_foreground),
    )
    .size(ButtonSize::IconExtraSmall)
    .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)))
    .render(t)
    .debug_selector(move || format!("go-open-{path}"));
    let brief = inline_description::<true>(g, path, super::super::fields::INTENT, window, cx)
        .line_height(px(18.))
        .py(px(2.));
    let row = row_surface(peek, open, t);
    let top = div().flex().items_center().pr(px(5.));
    if !open {
        let (icon, _) = g.sidebar.catalog.icon(kind, t);
        let overview = overview(button, icon, name, brief, t);
        return row
            .py(px(5.))
            .child(top.child(overview).child(on_row_hover(open_tab, t)));
    }

    let comment = comment(button, brief, peek, t).child(on_row_hover(open_tab, t));
    let logic = level == Layer::Logic;
    let toggle = g
        .session()
        .inspector
        .read(cx)
        .value(path, Group::Content, "Body")
        .map(|_| body_toggle(path, state, logic, t, cx));
    let source = code
        .unwrap()
        .render(g, path, Some(Peek { logic, toggle }), window, cx)
        .debug_selector(move || format!("go-detail-{path}"));
    row.pt(px(7.)).child(comment).child(source)
}
