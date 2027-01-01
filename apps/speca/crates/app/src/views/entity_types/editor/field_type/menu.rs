use super::{Choice, Container, Cx, Kind, Name, TypePicker, WorkspaceScreen, column};
use crate::models::inspector::types::{Package, Source};
use components::{Icon, Input, InputGroup, InputSize, ScrollArea, Theme, Tree, TreeItem, UiText};
use gpui::{Div, Entity, ScrollHandle, Window, div, prelude::*};
use std::{cell::Cell, collections::HashSet};

const VALUES: [Kind; 5] = [
    Kind::Text,
    Kind::Markdown,
    Kind::Number,
    Kind::Boolean,
    Kind::Choice(&[]),
];

#[derive(Default)]
struct Browser {
    query: String,
    collapsed: HashSet<Name>,
    collapsed_matches: HashSet<Name>,
    scroll: ScrollHandle,
    revealed: Cell<bool>,
}

impl Browser {
    fn new(packages: &[Package], owner: Option<Name>) -> Self {
        let collapsed = packages
            .iter()
            .filter(|p| p.source == Source::Plugin && Some(p.name) != owner)
            .map(|p| p.name)
            .collect();
        Self {
            collapsed,
            ..Self::default()
        }
    }

    fn toggle(&mut self, package: Name) {
        let closed = if self.query.trim().is_empty() {
            &mut self.collapsed
        } else {
            &mut self.collapsed_matches
        };
        if !closed.remove(package) {
            closed.insert(package);
        }
    }
}

impl TypePicker {
    fn item(&self, choice: Choice, selected: bool, t: Theme, cx: &Cx) -> TreeItem {
        let name = choice.label();
        let entity = matches!(choice, Choice::Value(Kind::Entity(_)));
        let id = if entity {
            format!("entity-choice-{name}")
        } else {
            format!("type-choice-{name}")
        };
        let (icon, color) = choice.icon(t);
        let picker = self.clone();
        TreeItem::new(id, name, usize::from(entity))
            .icon(icon, color)
            .selected(selected)
            .full_row_highlight()
            .on_activate(cx.listener(move |g, _, window, cx| picker.choose(choice, g, window, cx)))
    }

    fn options(
        &self,
        packages: &[Package],
        browser: &Entity<Browser>,
        t: Theme,
        cx: &Cx,
    ) -> (Option<Tree>, Option<Choice>) {
        let state = browser.read(cx);
        let query = state.query.trim().to_lowercase();
        let matches = |name: &str| query.is_empty() || name.to_lowercase().contains(&query);
        let collapsed = if query.is_empty() {
            &state.collapsed
        } else {
            &state.collapsed_matches
        };
        let mut tree = Tree::new("type-options", &state.scroll, []);
        let heading = |label: Name| {
            div()
                .px_2()
                .py_1()
                .meta_text()
                .text_color(t.muted_foreground)
                .child(label)
        };
        let mut active = None;
        let mut empty = true;
        let mut item = |choice| {
            empty = false;
            let selected = if query.is_empty() {
                self.current == Some(choice)
            } else {
                active.is_none()
            };
            if selected {
                active = Some(choice);
            }
            self.item(choice, selected, t, cx)
        };
        if !self.entities_only {
            let mut items = |options: &[Choice]| {
                options
                    .iter()
                    .copied()
                    .filter(|c| matches(&c.label()))
                    .map(&mut item)
                    .collect::<Vec<_>>()
            };
            tree = tree.section(heading("Values"), items(&VALUES.map(Choice::Value)));
            tree = tree.section(
                heading("Collections"),
                items(&[Container::Array, Container::Map].map(Choice::Container)),
            );
        }

        let mut entities = Vec::new();
        for package in packages {
            let name = package.name;
            let package_match = matches(name);
            let mut types = package
                .types
                .iter()
                .filter(|ty| package_match || matches(ty.name))
                .peekable();
            if types.peek().is_none() {
                continue;
            }
            let open = !collapsed.contains(name);
            let toggle = browser.clone();
            entities.push(
                TreeItem::new(format!("type-choice-package-{name}"), name, 0)
                    .icon(Icon::Layers, t.chart[3])
                    .detail(package.origin())
                    .branch(open, move |_, _, cx| {
                        toggle.update(cx, |state, cx| {
                            state.toggle(name);
                            cx.notify();
                        })
                    }),
            );
            if open {
                for ty in types {
                    let choice = Choice::Value(Kind::Entity(ty.name));
                    entities.push(item(choice));
                }
            }
        }
        if empty && entities.is_empty() {
            return (None, None);
        }
        let tree = if self.entities_only {
            Tree::new("type-options", &state.scroll, entities)
        } else {
            tree.section(heading("Entity types"), entities)
        };
        if !state.revealed.replace(true) {
            tree.reveal_selected();
        }
        (Some(tree), active)
    }

    pub(super) fn menu(
        &self,
        g: &WorkspaceScreen,
        owner: Option<Name>,
        window: &mut Window,
        cx: &mut Cx,
    ) -> Div {
        let t = g.theme;
        let packages = &g.sidebar.catalog.library.packages;
        let browser = window.use_keyed_state(("type-browser", self.depth), cx, |_, _| {
            Browser::new(packages, owner)
        });
        let (tree, active) = self.options(packages, &browser, t, cx);
        let empty = tree.is_none();
        let state = browser.read(cx);
        let scroll = state.scroll.clone();
        let query_input = Input::new("type-query", state.query.clone())
            .size(InputSize::Small)
            .placeholder("Search types or packages")
            .on_change({
                let browser = browser.clone();
                move |text, _, cx| {
                    browser.update(cx, |state, cx| {
                        state.query.clone_from(text);
                        state.collapsed_matches.clear();
                        state.scroll.scroll_to_item(0);
                        cx.notify();
                    })
                }
            });
        let picker = self.clone();
        let search = InputGroup::new("type-search", query_input)
            .bordered(false)
            .inline_start(Icon::Search.render(15., t.muted_foreground))
            .editor_style(|s| {
                s.aria_label("Search types or packages")
                    .debug_selector(|| "type-search".into())
            })
            .render(t, window, cx)
            .on_key_down(
                cx.listener(move |g, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "down" if !empty => window.focus_next(cx),
                        "enter" => {
                            if let Some(choice) = active {
                                picker.choose(choice, g, window, cx);
                            }
                        }
                        _ => return,
                    }
                    cx.stop_propagation();
                    window.prevent_default();
                }),
            );
        let body = column().p_1().child(
            div()
                .flex_none()
                .border_b_1()
                .border_color(t.border)
                .pb_1()
                .child(search),
        );
        match tree {
            Some(tree) => {
                let viewport = tree
                    .render(t, window, cx)
                    .pr_2()
                    .debug_selector(|| "type-results".into())
                    .aria_label("Available types");
                body.child(
                    ScrollArea::new("types-scroll", &scroll)
                        .render_with_viewport(viewport, t, window, cx)
                        .tab_stop(false)
                        .flex()
                        .flex_col()
                        .min_h_0(),
                )
            }
            None => body.child(
                div()
                    .p_3()
                    .text_center()
                    .text_color(t.muted_foreground)
                    .child("No matching types"),
            ),
        }
    }
}
