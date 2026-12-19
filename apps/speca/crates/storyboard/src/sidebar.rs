use crate::{
    Gallery,
    catalog::{Section, Story},
    stories::STORIES,
};
use components::{Icon, OverlaySide, Placement, Spinner, Theme, Tooltip};
use gpui::{
    Context, Div, ElementId, FontWeight, Keystroke, Role, Stateful, Window, div, prelude::*, px,
};

pub fn action(id: impl Into<ElementId>, name: &'static str, t: Theme) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(7.))
        .hover(|s| s.bg(t.secondary))
        .focus_visible(|s| s.bg(t.accent).text_color(t.primary))
}

enum Row {
    Group(&'static str),
    Story(&'static Story),
}

fn change_color(t: Theme) -> gpui::Hsla {
    if t.dark { t.chart[1] } else { t.ring }
}

impl Gallery {
    fn section(&self) -> Section {
        self.empty_section.unwrap_or(self.story.definition.section)
    }

    fn first_changed(&self, section: Section) -> Option<&'static Story> {
        STORIES
            .iter()
            .find(|story| story.section == section && self.changes.reason(story.name).is_some())
    }

    pub(crate) fn select_section(
        &mut self,
        section: Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.section() == section {
            self.show_sidebar = !self.show_sidebar || !self.query.is_empty();
            self.clear_search();
            window.focus(&self.focus, cx);
            cx.notify();
            return;
        }
        let last = self.last_story.get(&section).copied();
        let target = if self.changed_only {
            last.filter(|s| self.changes.reason(s.name).is_some())
                .or_else(|| self.first_changed(section))
                .or(last)
        } else {
            last
        };
        self.show_sidebar = true;
        if let Some(story) = target.or_else(|| STORIES.iter().find(|s| s.section == section)) {
            self.select(story, window, cx);
        } else {
            self.remember_story();
            self.empty_section = Some(section);
            self.review = None;
            self.stop_picking(window, cx);
            self.clear_search();
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    fn remember_story(&mut self) {
        let previous = self.story.definition;
        self.last_story.insert(previous.section, previous);
    }

    fn select(&mut self, story: &'static Story, window: &mut Window, cx: &mut Context<Self>) {
        self.remember_story();
        self.empty_section = None;
        self.set_story(story, 0, cx);
        self.collapsed.remove(story.group_label());
        self.clear_search();
        window.focus(&self.focus, cx);
    }

    fn matches_scope(&self, story: &Story) -> bool {
        if self.query.is_empty() {
            story.section == self.section()
        } else {
            story.matches(&self.query)
        }
    }

    fn counts(&self, matches: impl Fn(&Story) -> bool) -> (usize, usize) {
        let mut total = 0;
        let mut changed = 0;
        for story in STORIES.iter().filter(|story| matches(story)) {
            total += 1;
            changed += usize::from(self.changes.reason(story.name).is_some());
        }
        (total, changed)
    }

    // Scrolling and keyboard selection use the same rows as the sidebar.
    fn story_rows(&self) -> Vec<Row> {
        let section = self.section();
        let searching = !self.query.is_empty();
        let mut rows = Vec::new();
        let mut previous_group = None;
        for story in STORIES {
            if !self.matches_scope(story)
                || (self.changed_only && self.changes.reason(story.name).is_none())
            {
                continue;
            }
            let group = story.group_label();
            if previous_group != Some(group) {
                previous_group = Some(group);
                if searching || group != section.name() {
                    rows.push(Row::Group(group));
                }
            }
            if searching || self.changed_only || !self.collapsed.contains(group) {
                rows.push(Row::Story(story));
            }
        }
        rows
    }

    pub fn clear_search(&mut self) {
        self.query.clear();
        self.reveal_story();
    }

    fn reveal_story(&self) {
        if let Some(index) = self.story_rows().iter().position(
            |row| matches!(row, Row::Story(story) if story.name == self.story.definition.name),
        ) {
            self.story_list.scroll_to_item(index);
        } else {
            self.story_list.scroll_to_item(0);
        }
    }

    pub fn search_key(&mut self, key: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        match key.key.as_str() {
            "enter" => {
                if let Some(story) = self
                    .story_rows()
                    .into_iter()
                    .filter_map(|row| match row {
                        Row::Group(_) => None,
                        Row::Story(story) => Some(story),
                    })
                    .min_by_key(|s| !s.name.eq_ignore_ascii_case(self.query.trim()))
                {
                    self.select(story, window, cx);
                }
                return;
            }
            "backspace" if key.modifiers.platform || key.modifiers.control => self.query.clear(),
            "backspace" => {
                self.query.pop();
            }
            "v" if key.modifiers.platform || key.modifiers.control => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.query.extend(text.trim().chars().take(64));
                }
            }
            _ if !key.modifiers.platform && !key.modifiers.control && self.query.len() < 64 => {
                if let Some(ch) = &key.key_char {
                    self.query.push_str(ch);
                }
            }
            _ => return,
        }
        if self.query.is_empty() {
            self.clear_search();
        } else {
            self.story_list.scroll_to_item(0);
        }
    }

    pub fn activity_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        div()
            .id("activity-bar")
            .role(Role::Navigation)
            .aria_label("Storyboard sections")
            .flex()
            .flex_col()
            .items_center()
            .flex_none()
            .w(px(52.))
            .h_full()
            .border_r_1()
            .border_color(t.border)
            .gap(px(6.))
            .child(
                div()
                    .mt(px(12.))
                    .mb(px(8.))
                    .size(px(28.))
                    .rounded(px(8.))
                    .bg(t.primary)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::Layers.render(21., t.primary_foreground)),
            )
            .children(Section::ALL.map(|section| {
                let name = section.name();
                let (total, changed) = self.counts(|story| story.section == section);
                let active = section == self.section();
                let color = if active {
                    t.primary
                } else {
                    t.muted_foreground
                };
                let button = action("section", name, t)
                    .debug_selector(move || format!("section-{name}"))
                    .aria_selected(active)
                    .relative()
                    .size(px(36.))
                    .justify_center()
                    .focus_visible(|s| s.shadow(vec![t.focus_ring(0.45)]))
                    .when(active, |s| {
                        s.bg(t.accent).child(
                            div()
                                .absolute()
                                .left(px(-8.))
                                .top(px(7.))
                                .w(px(3.))
                                .h(px(22.))
                                .rounded_r(px(2.))
                                .bg(t.primary),
                        )
                    })
                    .child(section.icon().render(22., color))
                    .when(changed > 0, |s| {
                        s.child(
                            div()
                                .absolute()
                                .top(px(2.))
                                .right(px(2.))
                                .size(px(6.))
                                .rounded_full()
                                .bg(change_color(t)),
                        )
                    })
                    .on_click(cx.listener(move |gallery, _, window, cx| {
                        gallery.select_section(section, window, cx);
                    }));
                Tooltip::new(
                    name,
                    button,
                    format!("{name} · {changed} of {total} changed"),
                )
                .placement(Placement::new(OverlaySide::Right))
                .render(t, window, cx)
            }))
    }

    fn search_box(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let editing = self.search.is_focused(window);
        let empty = self.query.is_empty();
        let shortcut = if cfg!(target_os = "macos") {
            "⌘ K"
        } else {
            "Ctrl K"
        };
        div()
            .id("search")
            .track_focus(&self.search)
            .role(Role::SearchInput)
            .aria_label("Find a story")
            .aria_value(self.query.clone())
            .cursor_text()
            .flex()
            .items_center()
            .h(px(34.))
            .flex_none()
            .mx(px(14.))
            .px(px(9.))
            .gap(px(7.))
            .rounded(px(8.))
            .border_1()
            .border_color(t.border)
            .bg(t.background)
            .focus(|s| s.border_color(t.ring))
            .child(Icon::Search.render(16., t.muted_foreground))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .text_size(px(13.))
                    .text_color(if empty {
                        t.muted_foreground
                    } else {
                        t.foreground
                    })
                    .child(if empty {
                        "Find a story".to_string()
                    } else {
                        self.query.clone()
                    }),
            )
            .when(empty && !editing, |s| {
                s.child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(17.))
                        .px(px(4.))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(t.border)
                        .text_color(t.muted_foreground)
                        .child(shortcut),
                )
            })
            .when(!empty, |s| {
                s.child(
                    action("clear", "Clear search", t)
                        .size(px(18.))
                        .justify_center()
                        .child(Icon::Close.render(14., t.muted_foreground))
                        .on_click(cx.listener(|gallery, _, window, cx| {
                            gallery.clear_search();
                            window.focus(&gallery.search, cx);
                            cx.notify();
                        })),
                )
            })
    }

    fn filters(&self, cx: &Context<Self>) -> Div {
        let t = self.theme;
        let (total, changed) = self.counts(|story| self.matches_scope(story));
        let filter = |label: &'static str, count: usize, changed_only: bool| {
            let selected = self.changed_only == changed_only;
            action(label, label, t)
                .debug_selector(move || format!("filter-{label}"))
                .aria_label(format!("{label} ({count})"))
                .aria_selected(selected)
                .h_full()
                .flex_1()
                .justify_center()
                .gap(px(6.))
                .rounded(px(6.))
                .text_color(t.muted_foreground)
                .when(selected, |s| {
                    s.bg(t.background)
                        .shadow(vec![t.surface_ring()])
                        .text_color(t.foreground)
                })
                .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
                .child(label)
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(if changed_only && changed > 0 {
                            change_color(t)
                        } else {
                            t.muted_foreground
                        })
                        .child(count.to_string()),
                )
                .when(
                    changed_only && self.changes.scanning && self.changes.error.is_none(),
                    |s| {
                        s.gap_1()
                            .aria_label(format!("Changed ({count}) · Checking for changes"))
                            .child(Spinner::new().size(12.).color(t.muted_foreground).render(t))
                    },
                )
                .when_some(
                    self.changes.error.as_ref().filter(|_| changed_only),
                    |s, error| {
                        let detail: gpui::SharedString =
                            error.chars().take(240).collect::<String>().into();
                        s.gap_1()
                            .aria_label(format!("Changed ({count}) · Change check incomplete"))
                            .child(Icon::Warning.render(12., t.destructive))
                            .tooltip(move |_, cx| {
                                cx.new(|_| crate::preview::Tooltip(detail.clone(), t))
                                    .into()
                            })
                    },
                )
                .on_click(cx.listener(move |g, _, window, cx| {
                    g.changed_only = changed_only;
                    if changed_only
                        && g.query.is_empty()
                        && g.changes.reason(g.story.definition.name).is_none()
                        && let Some(story) = g.first_changed(g.section())
                    {
                        g.select(story, window, cx);
                    } else {
                        g.reveal_story();
                        cx.notify();
                    }
                }))
        };
        div()
            .flex()
            .flex_none()
            .h(px(32.))
            .mx(px(14.))
            .mt(px(10.))
            .p(px(3.))
            .rounded(px(8.))
            .bg(t.secondary)
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .child(filter("All", total, false))
            .child(filter("Changed", changed, true))
    }

    fn group_heading(&self, group: &'static str, cx: &Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let open = !self.collapsed.contains(group);
        let arrow = if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let id = (ElementId::from("group"), group);
        let heading = if self.query.is_empty() && !self.changed_only {
            action(id, group, t)
                .aria_expanded(open)
                .justify_between()
                .child(group)
                .child(arrow.render(13., t.muted_foreground))
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    if open {
                        gallery.collapsed.insert(group);
                    } else {
                        gallery.collapsed.remove(group);
                    }
                    cx.notify();
                }))
        } else {
            div().id(id).flex().items_center().child(group)
        };
        heading
            .debug_selector(move || format!("group-{group}"))
            .mt(px(12.))
            .h(px(30.))
            .px(px(10.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(12.))
            .text_color(t.muted_foreground)
    }

    fn story_link(&self, story: &'static Story, cx: &Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let active = self.empty_section.is_none() && story.name == self.story.definition.name;
        let reason = self.changes.reason(story.name);
        let color = if reason.is_some() {
            change_color(t)
        } else if active {
            t.primary
        } else {
            t.muted_foreground
        };
        action(story.name, story.name, t)
            .debug_selector(move || format!("story-{}", story.name))
            .aria_selected(active)
            .h(px(35.))
            .px(px(10.))
            .my(px(1.))
            .gap(px(10.))
            .text_size(px(13.5))
            .font_weight(FontWeight::MEDIUM)
            .when(active, |s| {
                s.bg(t.accent)
                    .text_color(t.primary)
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .child(story.icon.render(17., color))
            .child(div().flex_1().truncate().child(story.name))
            .when_some(reason, |s, reason| {
                s.text_color(color)
                    .aria_label(format!("{} · {reason}", story.name))
                    .tooltip(move |_, cx| {
                        cx.new(|_| crate::preview::Tooltip(reason.into(), t)).into()
                    })
                    .child(div().size(px(6.)).rounded_full().bg(color))
            })
            .on_click(cx.listener(move |gallery, _, window, cx| gallery.select(story, window, cx)))
    }

    pub fn sidebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let rows = self.story_rows();
        let title = if self.query.is_empty() {
            self.section().name()
        } else {
            "Search results"
        };
        let list = div()
            .id("stories")
            .track_scroll(&self.story_list)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(10.))
            .pt(px(6.))
            .pb(px(18.))
            .when(rows.is_empty(), |s| {
                s.child(
                    div()
                        .text_color(t.muted_foreground)
                        .p_4()
                        .text_size(px(13.))
                        .child(if self.empty_section.is_some() && self.query.is_empty() {
                            "No stories yet"
                        } else if !self.changed_only {
                            "No matching stories"
                        } else if self.changes.scanning {
                            "Checking for changes…"
                        } else if self.changes.error.is_some() {
                            "Change check incomplete"
                        } else if self.query.is_empty() {
                            "No changes in this section"
                        } else {
                            "No matching changes"
                        }),
                )
            })
            .children(rows.into_iter().map(|row| match row {
                Row::Group(group) => self.group_heading(group, cx),
                Row::Story(story) => self.story_link(story, cx),
            }));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(212.))
            .h_full()
            .bg(t.sidebar)
            .border_r_1()
            .border_color(t.border)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .pl(px(18.))
                    .pr(px(10.))
                    .justify_between()
                    .h(px(54.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(16.))
                    .child(div().min_w_0().truncate().child(title))
                    .child(self.build_status.button(t, true, cx)),
            )
            .child(self.search_box(window, cx))
            .child(self.filters(cx))
            .child(list)
    }
}
