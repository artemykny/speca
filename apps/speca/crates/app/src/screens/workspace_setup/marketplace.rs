use super::{InstallError, Page, SetupEvent, SetupView, TypeId, WorkspaceSetup, column, row};
use components::{
    Button, ButtonSize, ButtonVariant, Dialog, Icon, Input, InputGroup, Item, ItemSize, ScrollArea,
    Separator, Tooltip, TreeItem, UiText,
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, KeyDownEvent, Pixels, Role, ScrollHandle, Size,
    Stateful, Window, div, prelude::*, px,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    Market(usize),
    Package(usize, usize),
    Type(TypeId),
}

pub struct RootTypePicker<'a> {
    pub query: &'a str,
    pub local: bool,
    pub results: AnyElement,
    pub error: Option<InstallError>,
}

#[derive(Clone, Copy)]
pub enum MarketplaceRow<'a> {
    Marketplace {
        name: &'a str,
        expanded: bool,
    },
    Package {
        name: &'static str,
        expanded: bool,
    },
    Type {
        name: &'static str,
        selected: bool,
        highlighted: bool,
    },
}

impl WorkspaceSetup {
    pub(super) fn open_picker(&mut self, cx: &mut Context<Self>) {
        self.filter("", cx);
        self.show(Page::Marketplace, cx);
    }

    pub(super) fn filter(&mut self, query: &str, cx: &mut Context<Self>) {
        self.query = query.to_owned();
        self.highlighted = None;
        self.error = None;
        self.collapsed_markets.clear();
        self.expanded_packages.clear();
        if !query.trim().is_empty() {
            for id in self.results() {
                self.expanded_packages.insert((id.market, id.package));
            }
        }
        self.type_list.scroll_to_item(0);
        cx.notify();
    }

    fn results(&self) -> Vec<TypeId> {
        let query = self.query.trim().to_lowercase();
        let matches = |s: &str| query.is_empty() || s.to_lowercase().contains(&query);
        let mut results = Vec::new();
        for (market, source) in self.marketplaces.iter().enumerate() {
            let all = matches(&source.name);
            for (package, group) in source.packages.iter().enumerate() {
                let whole_package = all || matches(group.name);
                for (kind, ty) in group.types.iter().enumerate() {
                    if whole_package || matches(ty.name) {
                        results.push(TypeId {
                            market,
                            package,
                            kind,
                        });
                    }
                }
            }
        }
        results
    }

    fn entries(&self, results: &[TypeId]) -> Vec<Entry> {
        let mut entries = Vec::new();
        for market in results.chunk_by(|a, b| a.market == b.market) {
            let m = market[0].market;
            entries.push(Entry::Market(m));
            if self.collapsed_markets.contains(&m) {
                continue;
            }
            for package in market.chunk_by(|a, b| a.package == b.package) {
                let p = package[0].package;
                entries.push(Entry::Package(m, p));
                if self.expanded_packages.contains(&(m, p)) {
                    entries.extend(package.iter().copied().map(Entry::Type));
                }
            }
        }
        entries
    }

    fn reveal(&self, entry: Entry) {
        let rows = self.entries(&self.results());
        if let Some(i) = rows.iter().position(|&e| e == entry) {
            // Keep at least the first child on screen when opening a group near the bottom.
            let has_child = matches!(
                (entry, rows.get(i + 1)),
                (Entry::Market(_), Some(Entry::Package(..)))
                    | (Entry::Package(..), Some(Entry::Type(_)))
            );
            self.type_list
                .scroll_to_item(if has_child { i + 1 } else { i });
        }
    }

    pub(super) fn reveal_marketplace(&self, index: usize) {
        self.reveal(Entry::Market(index));
    }

    fn activate(&mut self, entry: Entry, cx: &mut Context<Self>) {
        match entry {
            Entry::Market(m) => {
                if !self.collapsed_markets.remove(&m) {
                    self.collapsed_markets.insert(m);
                    if self.highlighted.is_some_and(|id| id.market == m) {
                        self.highlighted = None;
                    }
                }
            }
            Entry::Package(m, p) => {
                if !self.expanded_packages.remove(&(m, p)) {
                    self.expanded_packages.insert((m, p));
                } else if self
                    .highlighted
                    .is_some_and(|id| (id.market, id.package) == (m, p))
                {
                    self.highlighted = None;
                }
            }
            Entry::Type(id) => return self.install(id, cx),
        }
        self.reveal(entry);
        cx.notify();
    }

    fn install(&mut self, id: TypeId, cx: &mut Context<Self>) {
        if self.selected != Some(id) {
            let market = &self.marketplaces[id.market];
            if let Err(reason) = (self.install_package)(market, &market.packages[id.package]) {
                self.error = Some((id, reason));
                self.reveal(Entry::Type(id));
                cx.notify();
                return;
            }
            self.selected = Some(id);
        }
        self.show(Page::Review, cx);
    }

    pub(super) fn submit_search(&mut self, cx: &mut Context<Self>) {
        let first = || {
            (!self.query.trim().is_empty())
                .then(|| self.results().first().copied())
                .flatten()
        };
        if let Some(id) = self.highlighted.or_else(first) {
            self.install(id, cx);
        }
    }

    pub(super) fn search_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = e.keystroke.key.as_str();
        if !matches!(key, "up" | "down") {
            return;
        }
        let results = self.results();
        let count = results.len();
        if count == 0 {
            return;
        }
        let current = results.iter().position(|&id| Some(id) == self.highlighted);
        let next = if key == "down" {
            current.map_or(0, |i| (i + 1) % count)
        } else {
            current.unwrap_or(0).checked_sub(1).unwrap_or(count - 1)
        };
        if current != Some(next) {
            let id = results[next];
            self.highlighted = Some(id);
            self.collapsed_markets.remove(&id.market);
            self.expanded_packages.insert((id.market, id.package));
            self.reveal(Entry::Type(id));
            cx.notify();
        }
        cx.stop_propagation();
        w.prevent_default();
    }

    pub(super) fn select_row(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(&entry) = self.entries(&self.results()).get(index) {
            self.activate(entry, cx);
        }
    }

    pub(super) fn preview_row(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(&Entry::Type(id)) = self.entries(&self.results()).get(index) {
            self.show(Page::Details(id), cx);
        }
    }

    pub(super) fn use_type(&mut self, cx: &mut Context<Self>) {
        let id = match self.page {
            Page::Details(id) => id,
            Page::Marketplace if let Some((id, _)) = self.error => id,
            _ => return,
        };
        self.install(id, cx);
    }

    pub(super) fn marketplace(
        &self,
        view: &SetupView,
        bounds: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = self
            .entries(&self.results())
            .into_iter()
            .map(|entry| match entry {
                Entry::Market(m) => MarketplaceRow::Marketplace {
                    name: &self.marketplaces[m].name,
                    expanded: !self.collapsed_markets.contains(&m),
                },
                Entry::Package(m, p) => MarketplaceRow::Package {
                    name: self.marketplaces[m].packages[p].name,
                    expanded: self.expanded_packages.contains(&(m, p)),
                },
                Entry::Type(id) => MarketplaceRow::Type {
                    name: self.root_type(id).name,
                    selected: self.selected == Some(id),
                    highlighted: self.highlighted == Some(id),
                },
            });
        let results = view.marketplace_tree(rows, &self.type_list, window, cx);
        let error = self.error.map(|(id, reason)| InstallError {
            package: self.marketplaces[id.market].packages[id.package].name,
            reason,
        });
        view.root_type_picker(
            RootTypePicker {
                query: &self.query,
                local: self.selected.is_none(),
                results: results.into_any_element(),
                error,
            },
            bounds,
            window,
            cx,
        )
    }
}

impl SetupView {
    fn search(&self, query: &str, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let t = self.theme;
        let focus = self.focus("type-search", window, cx);
        let search = Input::new("type-search", query.to_owned())
            .focus_handle(&focus)
            .placeholder("Search types, packages or marketplaces")
            .on_change(self.on(|query: &String| SetupEvent::Search(query.clone())))
            .on_submit(self.on(|_| SetupEvent::SubmitSearch));
        InputGroup::new("root-type-search", search)
            .inline_start(Icon::Search.render(16., t.muted_foreground))
            .render(t, window, cx)
            .aria_label("Search types, packages or marketplaces")
            .debug_selector(|| "root-type-search".into())
            .on_key_down(self.on(|event: &KeyDownEvent| SetupEvent::SearchKey(event.clone())))
    }

    fn local_type(&self, local: bool) -> Stateful<Div> {
        let t = self.theme;
        let mut default_type = Item::new("Workspace").size(ItemSize::Compact).action(
            div()
                .meta_text()
                .text_color(t.muted_foreground)
                .child("New local type"),
        );
        if local {
            default_type = default_type.action(Icon::Check.render(15., t.foreground));
        }
        default_type
            .render_selectable("use-local", local, t)
            .aria_label("Workspace (new local type)")
            .h(px(28.))
            .debug_selector(|| "use-local".into())
            .on_click(self.on(|_| SetupEvent::ChooseLocal))
    }

    fn type_row(
        &self,
        index: usize,
        name: &'static str,
        selected: bool,
        highlighted: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let t = self.theme;
        let key = format!("type-{index}");
        let select = TreeItem::new(key.clone(), name, 2)
            .icon(Icon::Type, t.muted_foreground)
            .selected(selected)
            .full_row_highlight()
            .on_activate(self.on(move |_| SetupEvent::Activate(index)))
            .render_row(t)
            .flex_1()
            .h(px(26.))
            .when(highlighted, |r| {
                r.bg(t.secondary).rounded(px(components::Theme::RADIUS_SM))
            })
            .debug_selector(move || format!("select-{name}"));
        let label = format!("Preview {name}");
        let preview = Button::icon_action(
            format!("preview-{key}"),
            label.clone(),
            Icon::Eye.render(16., t.muted_foreground),
        )
        .size(ButtonSize::IconExtraSmall)
        .on_click(self.on(move |_| SetupEvent::Preview(index)))
        .render(t)
        .debug_selector(move || format!("preview-{name}"));
        row()
            .flex_none()
            .gap_1()
            .child(select)
            .child(Tooltip::new(format!("preview-tip-{key}"), preview, label).render(t, window, cx))
    }

    fn tree_row(
        &self,
        index: usize,
        entry: MarketplaceRow<'_>,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let t = self.theme;
        let market = matches!(entry, MarketplaceRow::Marketplace { .. });
        let (tree_item, open, selector) = match entry {
            MarketplaceRow::Marketplace { name, expanded } => (
                TreeItem::new(format!("market-{index}"), name.to_owned(), 0)
                    .icon(Icon::Layers, t.foreground),
                expanded,
                format!("marketplace-{name}"),
            ),
            MarketplaceRow::Package { name, expanded } => (
                TreeItem::new(format!("package-{index}"), name, 1)
                    .icon(Icon::Box, t.muted_foreground),
                expanded,
                format!("package-{name}"),
            ),
            MarketplaceRow::Type {
                name,
                selected,
                highlighted,
            } => return self.type_row(index, name, selected, highlighted, window, cx),
        };
        let trigger = tree_item
            .full_row_highlight()
            .branch(open, self.on(move |_| SetupEvent::Activate(index)))
            .render_row(t)
            .h(px(26.))
            .when(market, |r| r.font_weight(FontWeight::SEMIBOLD))
            .debug_selector(move || selector.clone());
        column()
            .flex_none()
            .when(market && index > 0, |r| r.mt_1())
            .child(trigger)
    }

    pub fn marketplace_tree<'a>(
        &self,
        entries: impl IntoIterator<Item = MarketplaceRow<'a>>,
        scroll: &ScrollHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let t = self.theme;
        let mut rows = ScrollArea::new("root-types", scroll);
        let mut entries = entries.into_iter().peekable();
        if entries.peek().is_none() {
            rows = rows.child(
                div()
                    .py_3()
                    .text_center()
                    .text_color(t.muted_foreground)
                    .child("No matching types")
                    .debug_selector(|| "no-matching-types".into()),
            );
        }
        for (index, entry) in entries.enumerate() {
            rows = rows.child(self.tree_row(index, entry, window, cx));
        }
        rows.render_with_viewport(
            div()
                .id("type-rows")
                .role(Role::Tree)
                .aria_label("Marketplaces")
                .size_full()
                .flex()
                .flex_col()
                .pl_3()
                .pr_4()
                .py_2(),
            t,
            window,
            cx,
        )
        .size_full()
        .debug_selector(|| "type-list".into())
    }

    pub fn root_type_picker(
        &self,
        data: RootTypePicker<'_>,
        bounds: Size<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let t = self.theme;
        let search = self.search(data.query, window, cx);
        let close = Button::new("close-picker", "Close")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSmall)
            .icon(Icon::Close)
            .icon_color(t.muted_foreground)
            .on_click(self.on(|_| SetupEvent::Show(Page::Review)))
            .render(t)
            .debug_selector(|| "close-picker".into());
        let body = column()
            .size_full()
            .child(
                column()
                    .flex_none()
                    .p_3()
                    .gap_2()
                    .child(
                        row()
                            .child(div().min_w_0().flex_1().child(search))
                            .child(close),
                    )
                    .child(self.local_type(data.local)),
            )
            .child(Separator::new().render(t))
            .child(div().flex_1().min_h_0().child(data.results))
            .when_some(data.error, |body, error| {
                body.child(
                    div()
                        .flex_none()
                        .px_3()
                        .pb_2()
                        .child(self.install_error(error, true)),
                )
            })
            .child(Separator::new().render(t))
            .child(
                row().flex_none().px_3().py_2().child(
                    Button::new("connect-marketplace", "Connect marketplace")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .icon(Icon::Plus)
                        .on_click(self.on(|_| SetupEvent::Show(Page::Connect)))
                        .render(t)
                        .debug_selector(|| "connect-marketplace".into()),
                ),
            );
        let dialog = Dialog::new("choose-root-type", "Choose root type")
            .show_close(false)
            .body(body)
            .on_action(self.on(|_| SetupEvent::Show(Page::Review)));
        self.popup(dialog, bounds, 448., 492., window, cx)
    }
}
