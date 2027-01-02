mod review;
pub(super) use review::render as review;

use super::{
    Name,
    structured::{Code, Peek},
    view::column,
};
use app::views::source::outline::{
    self, Declaration, FileAction, FileHeader, FilterAction, Layer, comment, no_matches, overview,
    row_surface, stats,
};
use app::{
    WorkspaceScreen,
    entities::file_name,
    models::inspector::Group,
    views::{entity_view::inline_description, window_layout::open_file},
};
use components::{Button, ButtonSize, Icon, Theme};
use gpui::{Context, Div, Entity, Stateful, Window, prelude::*, px};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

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
    let s = state.read(cx);
    let controls = state.clone();
    let on_action = cx.listener(move |_, action: &FilterAction, _, cx| {
        controls.update(cx, |state, _| match action {
            FilterAction::Filter(text) => state.filter(text),
            FilterAction::Select(layer) => {
                state.default = *layer;
                state.rows.clear();
                state.source.clear();
                state.folds().clear();
            }
        });
        cx.notify();
    });
    outline::toolbar(
        s.default,
        s.query.clone(),
        Some(Rc::new(on_action)),
        t,
        window,
        cx,
    )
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
    let documentation =
        super::view::text(g.session().inspector.read(cx), package, "Documentation").to_owned();
    let mut list = outline::package(
        heading,
        documentation,
        stats,
        toolbar(&state, t, window, cx),
        t,
    );
    if groups.is_empty() {
        return list.child(no_matches(t));
    }
    for (file, rows) in groups {
        let hidden = if query.is_empty() {
            state.read(cx).hidden.contains(file)
        } else {
            state.read(cx).hidden_matches.contains(file)
        };
        let header = file_header(g, file, hidden, &state, None, cx);
        let mut declarations = None;
        if !hidden {
            let code = rows
                .iter()
                .any(|&p| state.read(cx).level(p) != Layer::Briefs)
                .then(|| Code::load(g, file, window, cx));
            let mut items = column();
            for path in rows {
                let item = window.with_element_namespace(("peek".into(), path), |window| {
                    row(g, path, &state, code.as_ref(), window, cx)
                });
                items = items.child(column().id(("entity-row".into(), path)).child(item));
            }
            declarations = Some(items.into_any_element());
        }
        list = list.child(outline::file_group(header, declarations));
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
    let is_review = review.is_some();
    let header = FileHeader {
        path: file,
        hidden,
        intent,
        review: review.map(|_| state.read(cx).source.contains(file)),
        change: review.and_then(|(_, change)| change.label(t)),
    };
    let on_action = cx.listener(move |g, action: &FileAction, _, cx| {
        if matches!(action, FileAction::Open) && !is_review {
            return open_file(g, file, cx);
        }
        toggle.update(cx, |state, _| {
            let files = match action {
                FileAction::Toggle => state.folds(),
                FileAction::Open => {
                    state.folds().remove(file);
                    &mut state.source
                }
            };
            if !files.remove(file) {
                files.insert(file);
            }
        });
        cx.notify();
    });
    header.render(t, Some(Rc::new(on_action)))
}

fn expand_button(
    path: Name,
    kind: Name,
    state: &Entity<Layers>,
    logic: bool,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let open = state.read(cx).level(path) != Layer::Briefs;
    let toggle = state.clone();
    outline::disclosure(path, kind, open, t).on_click(cx.listener(move |_, _, _, cx| {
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
    let button = expand_button(path, kind, state, false, t, cx);
    let open_tab = outline::open_button(path, t)
        .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)));
    let brief = inline_description::<true>(g, path, super::super::fields::INTENT, window, cx)
        .line_height(px(18.))
        .py(px(2.));
    let source = open.then(|| {
        let logic = level == Layer::Logic;
        let toggle = g
            .session()
            .inspector
            .read(cx)
            .value(path, Group::Content, "Body")
            .map(|_| body_toggle(path, state, logic, t, cx));
        code.unwrap()
            .render(g, path, Some(Peek { logic, toggle }), window, cx)
            .debug_selector(move || format!("go-detail-{path}"))
            .into_any_element()
    });
    Declaration {
        path,
        icon: g.sidebar.catalog.icon(kind, t).0,
        brief: brief.into_any_element(),
        source,
        peek,
    }
    .render(button, open_tab, t)
}
