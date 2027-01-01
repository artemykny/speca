use super::{Page, TypeId, WorkspaceSetup, column, row};
use components::{
    Button, ButtonSize, ButtonVariant, Dialog, Icon, Input, InputGroup, Item, ItemSize, ScrollArea,
    Separator, Tooltip, TreeItem, UiText,
};
use gpui::{
    AnyElement, Context, Div, FontWeight, KeyDownEvent, Pixels, Role, Size, Stateful, Window, div,
    prelude::*, px,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    Market(usize),
    Package(usize, usize),
    Type(TypeId),
}

impl WorkspaceSetup {
    pub(super) fn open_picker(&mut self, cx: &mut Context<Self>) {
        self.filter("", cx);
        self.show(Page::Marketplace, cx);
    }

    fn filter(&mut self, query: &str, cx: &mut Context<Self>) {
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

    fn search(
        &self,
        results: &[TypeId],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let focus = self.focus("type-search", window, cx);
        let first = results
            .first()
            .copied()
            .filter(|_| !self.query.trim().is_empty());
        let search = Input::new("type-search", self.query.clone())
            .focus_handle(&focus)
            .placeholder("Search types, packages or marketplaces")
            .on_change(cx.listener(|s, query: &String, _, cx| s.filter(query, cx)))
            .on_submit(cx.listener(move |s, _, _, cx| {
                if let Some(id) = s.highlighted.or(first) {
                    s.install(id, cx);
                }
            }));
        InputGroup::new("root-type-search", search)
            .inline_start(Icon::Search.render(16., t.muted_foreground))
            .render(t, window, cx)
            .aria_label("Search types, packages or marketplaces")
            .debug_selector(|| "root-type-search".into())
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                let key = e.keystroke.key.as_str();
                if !matches!(key, "up" | "down") {
                    return;
                }
                let results = s.results();
                let count = results.len();
                if count == 0 {
                    return;
                }
                let current = results.iter().position(|&id| Some(id) == s.highlighted);
                let next = if key == "down" {
                    current.map_or(0, |i| (i + 1) % count)
                } else {
                    current.unwrap_or(0).checked_sub(1).unwrap_or(count - 1)
                };
                if current != Some(next) {
                    let id = results[next];
                    s.highlighted = Some(id);
                    s.collapsed_markets.remove(&id.market);
                    s.expanded_packages.insert((id.market, id.package));
                    s.reveal(Entry::Type(id));
                    cx.notify();
                }
                cx.stop_propagation();
                w.prevent_default();
            }))
    }

    fn local_type(&self, cx: &Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let local = self.selected.is_none();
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
            .on_click(cx.listener(|s, _, _, cx| {
                s.selected = None;
                s.show(Page::Review, cx);
            }))
    }

    fn type_row(&self, id: TypeId, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let name = self.root_type(id).name;
        let key = format!("type-{}-{}-{}", id.market, id.package, id.kind);
        let select = TreeItem::new(key.clone(), name, 2)
            .icon(Icon::Type, t.muted_foreground)
            .selected(self.selected == Some(id))
            .full_row_highlight()
            .on_activate(cx.listener(move |s, _, _, cx| s.activate(Entry::Type(id), cx)))
            .render_row(t)
            .flex_1()
            .h(px(26.))
            .when(self.highlighted == Some(id), |r| {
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
        .on_click(cx.listener(move |s, _, _, cx| s.show(Page::Details(id), cx)))
        .render(t)
        .debug_selector(move || format!("preview-{name}"));
        row()
            .flex_none()
            .gap_1()
            .child(select)
            .child(Tooltip::new(format!("preview-tip-{key}"), preview, label).render(t, window, cx))
    }

    fn tree_row(&self, entry: Entry, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let (tree_item, open, selector) = match entry {
            Entry::Market(m) => {
                let name = &self.marketplaces[m].name;
                (
                    TreeItem::new(format!("market-{m}"), name.clone(), 0)
                        .icon(Icon::Layers, t.foreground),
                    !self.collapsed_markets.contains(&m),
                    format!("marketplace-{name}"),
                )
            }
            Entry::Package(m, p) => {
                let name = self.marketplaces[m].packages[p].name;
                (
                    TreeItem::new(format!("package-{m}-{p}"), name, 1)
                        .icon(Icon::Box, t.muted_foreground),
                    self.expanded_packages.contains(&(m, p)),
                    format!("package-{name}"),
                )
            }
            Entry::Type(id) => return self.type_row(id, window, cx),
        };
        let trigger = tree_item
            .full_row_highlight()
            .branch(open, cx.listener(move |s, _, _, cx| s.activate(entry, cx)))
            .render_row(t)
            .h(px(26.))
            .when(matches!(entry, Entry::Market(_)), |r| {
                r.font_weight(FontWeight::SEMIBOLD)
            })
            .debug_selector(move || selector.clone());
        column()
            .flex_none()
            .when(matches!(entry, Entry::Market(m) if m > 0), |r| r.mt_1())
            .child(trigger)
    }

    fn type_list(
        &self,
        results: &[TypeId],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let mut rows = ScrollArea::new("root-types", &self.type_list);
        if results.is_empty() {
            rows = rows.child(
                div()
                    .py_3()
                    .text_center()
                    .text_color(t.muted_foreground)
                    .child("No matching types"),
            );
        }
        for entry in self.entries(results) {
            rows = rows.child(self.tree_row(entry, window, cx));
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
        .flex_1()
        .min_h_0()
        .debug_selector(|| "type-list".into())
    }

    pub(super) fn marketplace(
        &self,
        extent: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.theme;
        let results = self.results();
        let search = self.search(&results, window, cx);
        let close = Button::new("close-picker", "Close")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSmall)
            .icon(Icon::Close)
            .icon_color(t.muted_foreground)
            .on_click(cx.listener(|s, _, _, cx| s.show(Page::Review, cx)))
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
                    .child(self.local_type(cx)),
            )
            .child(Separator::new().render(t))
            .child(self.type_list(&results, window, cx))
            .when_some(self.error, |body, (id, reason)| {
                body.child(
                    div()
                        .flex_none()
                        .px_3()
                        .pb_2()
                        .child(self.install_error(id, reason, cx)),
                )
            })
            .child(Separator::new().render(t))
            .child(
                row().flex_none().px_3().py_2().child(
                    Button::new("connect-marketplace", "Connect marketplace")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .icon(Icon::Plus)
                        .on_click(cx.listener(|s, _, _, cx| s.show(Page::Connect, cx)))
                        .render(t)
                        .debug_selector(|| "connect-marketplace".into()),
                ),
            );
        Dialog::new("choose-root-type", "Choose root type")
            .show_close(false)
            .body(body)
            .on_action(cx.listener(|s, _, _, cx| s.show(Page::Review, cx)))
            .render_popup(extent, t, window, cx)
    }

    fn install(&mut self, id: TypeId, cx: &mut Context<Self>) {
        if self.selected != Some(id) {
            if let Some(reason) = self.install_failure.take() {
                self.error = Some((id, reason));
                self.reveal(Entry::Type(id));
                cx.notify();
                return;
            }
            self.selected = Some(id);
        }
        self.show(Page::Review, cx);
    }

    pub(super) fn use_button(&self, id: TypeId, cx: &Context<Self>) -> Stateful<Div> {
        let name = self.root_type(id).name;
        let retry = self.error.is_some_and(|(failed, _)| failed == id);
        let label = if retry {
            "Try again".to_owned()
        } else {
            format!("Use {name}")
        };
        Button::new("use-type", label)
            .size(if matches!(self.page, Page::Details(_)) {
                ButtonSize::Default
            } else {
                ButtonSize::ExtraSmall
            })
            .on_click(cx.listener(move |s, _, _, cx| s.install(id, cx)))
            .render(self.theme)
            .debug_selector(|| "use-type".into())
    }
}
