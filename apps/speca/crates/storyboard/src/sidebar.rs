use crate::{
    Gallery,
    catalog::{Story, StoryState},
    stories::STORIES,
};
use components::{Icon, Theme};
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

impl Gallery {
    fn select(&mut self, story: &'static Story, window: &mut Window, cx: &mut Context<Self>) {
        self.preview_changed();
        self.story = StoryState::new(story, 0);
        self.collapsed.remove(story.group);
        self.query.clear();
        // Search results expand the list again after selection.
        let mut row = 0;
        let mut group = "";
        for entry in STORIES {
            if group != entry.group {
                group = entry.group;
                row += 1;
            }
            if entry.name == story.name {
                self.story_list.scroll_to_item(row);
                break;
            }
            if !self.collapsed.contains(entry.group) {
                row += 1;
            }
        }
        self.show_actions = false;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn search_key(&mut self, key: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        match key.key.as_str() {
            "enter" => {
                if let Some(story) = STORIES
                    .iter()
                    .filter(|s| s.matches(&self.query))
                    .min_by_key(|s| !s.name.eq_ignore_ascii_case(self.query.trim()))
                {
                    self.select(story, window, cx);
                }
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
            _ => {}
        }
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
                            gallery.query.clear();
                            window.focus(&gallery.search, cx);
                            cx.notify();
                        })),
                )
            })
    }

    pub fn sidebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let mut list = div()
            .id("stories")
            .track_scroll(&self.story_list)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(10.))
            .pb(px(18.));
        let mut groups = Vec::new();
        for story in STORIES.iter().filter(|s| s.matches(&self.query)) {
            if !groups.contains(&story.group) {
                groups.push(story.group);
            }
        }
        if groups.is_empty() {
            list = list.child(
                div()
                    .text_color(t.muted_foreground)
                    .p_4()
                    .child("No matching stories"),
            );
        }
        for group in groups {
            let open = !self.query.is_empty() || !self.collapsed.contains(group);
            let arrow = if open {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            list = list.child(
                action(group, group, t)
                    .mt(px(18.))
                    .h(px(30.))
                    .px(px(10.))
                    .aria_expanded(open)
                    .justify_between()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(12.))
                    .text_color(t.muted_foreground)
                    .child(group)
                    .child(arrow.render(13., t.muted_foreground))
                    .on_click(cx.listener(move |gallery, _, _, cx| {
                        gallery.query.clear();
                        if open {
                            gallery.collapsed.insert(group);
                        } else {
                            gallery.collapsed.remove(group);
                        }
                        cx.notify();
                    })),
            );
            if !open {
                continue;
            }
            for story in STORIES
                .iter()
                .filter(|s| s.group == group && s.matches(&self.query))
            {
                let active = story.name == self.story.definition.name;
                list = list.child(
                    action(story.name, story.name, t)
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
                        .child(story.icon.render(
                            17.,
                            if active {
                                t.primary
                            } else {
                                t.muted_foreground
                            },
                        ))
                        .child(story.name)
                        .on_click(cx.listener(move |gallery, _, window, cx| {
                            gallery.select(story, window, cx)
                        })),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(228.))
            .h_full()
            .bg(t.sidebar)
            .border_r_1()
            .border_color(t.border)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(10.))
                    .px(px(18.))
                    .h(px(68.))
                    .child(
                        div()
                            .size(px(29.))
                            .rounded(px(8.))
                            .bg(t.primary)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Icon::Layers.render(21., t.primary_foreground)),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(17.))
                            .child("Speca"),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(t.muted_foreground)
                            .child("Storyboard"),
                    ),
            )
            .child(self.search_box(window, cx))
            .child(list)
    }
}
