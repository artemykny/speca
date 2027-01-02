use super::{Name, Query};
use components::{
    Button, ButtonSize, Empty, Icon, Input, InputGroup, InputSize, Theme, UiText, control_focus,
};
use gpui::{
    App, Div, FocusHandle, FontWeight, Hsla, Role, SharedString, Stateful, UniformListScrollHandle,
    Window, div, prelude::*, px, relative, uniform_list,
};

pub(super) fn sidebar(name: SharedString, input: Stateful<Div>, list: Div, t: Theme) -> Div {
    let branch = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_1()
        .meta_text()
        .text_color(t.muted_foreground)
        .child(Icon::Branch.render(14., t.muted_foreground))
        .child(div().min_w_0().truncate().child(name));
    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .h(px(32.))
        .px_3()
        .child(
            div()
                .compact_text()
                .font_weight(FontWeight::MEDIUM)
                .child("Search"),
        )
        .child(branch);
    div()
        .size_full()
        .flex()
        .flex_col()
        .min_h_0()
        .child(header.flex_none())
        .child(div().flex_none().px(px(10.)).py_1().child(input))
        .child(list)
}

pub(super) struct SearchField {
    pub(super) input: Input,
    pub(super) clear: Option<Button>,
    popup: bool,
    focus: FocusHandle,
}

impl SearchField {
    pub(super) fn new(text: &str, focus: &FocusHandle, popup: bool, t: Theme) -> Self {
        let input = Input::new("entity-query", text.to_owned())
            .placeholder(if popup {
                "Search by name, type, path or text…"
            } else {
                "Search entities…"
            })
            .size(if popup {
                InputSize::Default
            } else {
                InputSize::Small
            })
            .focus_handle(focus);
        let clear = (!text.is_empty()).then(|| {
            Button::icon_action(
                "clear-query",
                "Clear search",
                Icon::XCircle.render(15., t.muted_foreground),
            )
        });
        Self {
            input,
            clear,
            popup,
            focus: focus.clone(),
        }
    }

    pub(super) fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let Self {
            input,
            clear,
            popup,
            focus,
        } = self;
        let mut group = InputGroup::new("entity-search-field", input)
            .bordered(!popup)
            .inline_start(Icon::Search.render(
                if popup { 19. } else { 14. },
                if focus.is_focused(window) {
                    t.blue()
                } else {
                    t.muted_foreground
                },
            ))
            .editor_style(move |s| {
                s.aria_label("Search entities")
                    .debug_selector(|| "entity-search-input".into())
                    .when(popup, |s| {
                        s.pl(px(10.)).text_size(px(16.)).line_height(px(22.))
                    })
            });
        if let Some(clear) = clear {
            group = group.inline_end(
                clear
                    .render(t)
                    .size(px(18.))
                    .debug_selector(|| "clear-entity-search".into()),
            );
        }
        group.render(t, window, cx)
    }
}

pub(super) fn filter_trigger(selected: Option<Name>, t: Theme) -> Stateful<Div> {
    let label = selected.unwrap_or("All types");
    Button::icon_action(
        "filter-trigger",
        format!("Filter by type, {label}"),
        div().truncate().child(label),
    )
    .popup_trigger()
    .size(ButtonSize::IconExtraSmall)
    .render(t)
    .w_auto()
    .px(px(6.))
    .gap_1()
    .meta_text()
    .flex_shrink_1()
    .text_color(if selected.is_some() {
        t.blue()
    } else {
        t.muted_foreground
    })
    .child(Icon::ChevronDown.render(11., t.muted_foreground))
    .debug_selector(|| "search-type-filter".into())
}

pub(super) fn list(
    count: usize,
    filtered: bool,
    popup: bool,
    filter: Stateful<Div>,
    scroll: &UniformListScrollHandle,
    t: Theme,
    rows: impl 'static + Fn(std::ops::Range<usize>, &mut Window, &mut App) -> Vec<Stateful<Div>>,
) -> Div {
    let summary = if count == 1 {
        "1 entity".to_owned()
    } else {
        format!("{count} entities")
    };
    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(34.))
        .flex_none()
        .pl(px(if popup { 16. } else { 12. }))
        .pr(px(6.))
        .gap_1()
        .child(
            div()
                .id("search-count")
                .role(Role::Status)
                .aria_label(summary.clone())
                .min_w_0()
                .truncate()
                .meta_text()
                .text_color(t.muted_foreground)
                .child(summary),
        )
        .child(filter.max_w(relative(0.66)));
    let list = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .pb(px(6.))
        .child(header);
    if count == 0 {
        return list.child(
            Empty::new("No matching entities")
                .compact(true)
                .description(if filtered {
                    "Try another type or change your search."
                } else {
                    "Try a different name or phrase."
                })
                .render(t)
                .px_3()
                .flex_1()
                .debug_selector(|| "no-matching-entities".into()),
        );
    }
    list.child(
        div()
            .id("results")
            .role(Role::ListBox)
            .aria_label("Matching entities")
            .debug_selector(|| "entity-results".into())
            .flex_1()
            .min_h_0()
            .mx(px(6.))
            .child(
                uniform_list("entity-results", count, rows)
                    .track_scroll(scroll)
                    .size_full(),
            ),
    )
}

#[derive(Clone)]
pub struct SearchResult {
    pub path: Name,
    pub label: SharedString,
    pub parent: String,
    pub kind: Name,
    pub icon: (Icon, Hsla),
    pub external: bool,
    pub excerpt: Option<String>,
}

impl SearchResult {
    pub(super) fn render(self, active: bool, query: &Query, t: Theme) -> Stateful<Div> {
        let Self {
            path,
            label,
            parent,
            kind,
            icon: (icon, tint),
            external,
            excerpt,
        } = self;
        let field = excerpt.is_some();
        let detail = excerpt.unwrap_or_else(|| parent.replace('/', " / "));
        div()
            .id(path)
            .role(Role::ListBoxOption)
            .aria_label(label.clone())
            .aria_description(format!("{} in {parent}", kind))
            .aria_selected(active)
            .debug_selector(move || format!("search-result-{path}"))
            .flex()
            .items_start()
            .gap(px(7.))
            .w_full()
            .h(px(44.))
            .px(px(8.))
            .py(px(5.))
            .rounded(px(Theme::RADIUS_MD))
            .cursor_pointer()
            .when_else(
                active,
                |s| s.bg(t.selection_fill()).aria_active_descendant(),
                |s| s.hover(|s| s.bg(t.secondary)),
            )
            .child(div().flex_none().pt(px(2.)).child(icon.render(15., tint)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .compact_text()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(query.highlight(label, t)),
                            )
                            .when(external, |s| {
                                s.child(Icon::Lock.render(12., t.muted_foreground))
                            })
                            .child(
                                div()
                                    .max_w(relative(0.42))
                                    .truncate()
                                    .compact_meta_text()
                                    .text_color(t.muted_foreground)
                                    .child(query.highlight(kind, t)),
                            ),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_ellipsis_start()
                            .compact_meta_text()
                            .text_color(t.muted_foreground)
                            .when(field, |s| s.text_ellipsis())
                            .child(query.highlight(detail, t)),
                    ),
            )
    }
}

pub struct SearchResults {
    pub query: &'static str,
    pub filter: Option<Name>,
    pub rows: Vec<SearchResult>,
    pub selected: usize,
}

impl SearchResults {
    pub fn input(&self, popup: bool, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let focus = control_focus("entity-search-focus", window, cx);
        SearchField::new(self.query, &focus, popup, t).render(t, window, cx)
    }

    pub fn list(self, popup: bool, t: Theme, window: &mut Window, cx: &mut App) -> Div {
        let scroll = window.use_keyed_state("entity-search-scroll", cx, |_, _| {
            UniformListScrollHandle::new()
        });
        let mut query = Query::default();
        query.set_text(self.query);
        list(
            self.rows.len(),
            self.filter.is_some(),
            popup,
            filter_trigger(self.filter, t),
            scroll.read(cx),
            t,
            move |range, _, _| {
                range
                    .map(|index| {
                        self.rows[index]
                            .clone()
                            .render(index == self.selected, &query, t)
                    })
                    .collect()
            },
        )
    }

    pub fn sidebar(
        self,
        branch: impl Into<SharedString>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        sidebar(
            branch.into(),
            self.input(false, t, window, cx),
            self.list(false, t, window, cx),
            t,
        )
    }
}
