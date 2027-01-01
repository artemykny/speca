mod catalog;
mod picker;
mod preview;
mod review;
mod sidebar;
mod stage;
mod stories;
#[cfg(test)]
mod tests;

use catalog::{Section, Story, StoryState};
use components::Theme;
use gpui::{
    App, Bounds, Context, FocusHandle, KeyDownEvent, Pixels, QuitMode, ScrollHandle, Size, TaskExt,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use std::collections::{HashMap, HashSet};

struct Gallery {
    story: StoryState,
    empty_section: Option<Section>,
    theme: Theme,
    grid: bool,
    expanded: bool,
    show_sidebar: bool,
    show_actions: bool,
    last_story: HashMap<Section, &'static Story>,
    collapsed: HashSet<&'static str>,
    focus: FocusHandle,
    search: FocusHandle,
    query: String,
    changed_only: bool,
    changes: review::Changes,
    build_status: review::BuildStatus,
    story_list: ScrollHandle,
    preview_size: Size<Option<Pixels>>,
    preview_scroll: ScrollHandle,
    review: Option<review::Review>,
    picking: bool,
    picked: Option<picker::Target>,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        picker::install(cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        // A preview can remove the focused element, e.g. after loading a sample.
        cx.on_focus_lost(window, |gallery, window, cx| {
            window.focus(&gallery.focus, cx);
        })
        .detach();
        Self {
            story: StoryState::new(stories::DEFAULT, 0),
            empty_section: None,
            theme: Theme::from_appearance(window.appearance()),
            grid: false,
            expanded: false,
            show_sidebar: true,
            show_actions: false,
            last_story: HashMap::new(),
            collapsed: HashSet::new(),
            focus,
            search: cx.focus_handle().tab_index(0).tab_stop(true),
            query: String::new(),
            changed_only: false,
            changes: review::Changes::default(),
            build_status: review::BuildStatus::default(),
            story_list: ScrollHandle::new(),
            preview_size: Size::default(),
            preview_scroll: ScrollHandle::new(),
            review: None,
            picking: false,
            picked: None,
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let command = key.modifiers.platform || key.modifiers.control;
        // The gallery owns focus immediately after choosing a screen.
        if command
            && self.focus.is_focused(window)
            && self.empty_section.is_none()
            && self.review.is_none()
            && !self.picking
            && self.story.example.search_shortcut(event, window, cx)
        {
            return;
        }
        match key.key.as_str() {
            "q" if command => cx.quit(),
            "tab" if key.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            "k" if command => {
                self.stop_picking(window, cx);
                self.expanded = false;
                self.show_sidebar = true;
                self.clear_search();
                window.focus(&self.search, cx);
            }
            "escape" if self.picking || self.picked.is_some() => self.stop_picking(window, cx),
            "escape" if self.review.is_some() => self.review = None,
            "escape" => {
                self.expanded = false;
                self.clear_search();
                window.focus(&self.focus, cx);
            }
            _ if self.search.is_focused(window) => self.search_key(key, window, cx),
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
        cx.notify();
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("storyboard")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .flex()
            // Keep the preview fixed when GPUI lays out its inspector beside the root.
            .w(window.viewport_size().width)
            .h_full()
            .when(self.picking, |root| {
                root.capture_any_mouse_up(|_, window, cx| {
                    window.refresh();
                    cx.stop_propagation();
                })
            })
            .bg(self.theme.background)
            .text_color(self.theme.foreground)
            .text_size(px(14.))
            .line_height(px(20.))
            .when(!self.expanded, |s| {
                s.child(self.activity_bar(window, cx))
                    .when(self.show_sidebar, |s| s.child(self.sidebar(window, cx)))
            })
            .when(self.empty_section.is_none(), |s| {
                s.child(self.preview(window, cx))
            })
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let session = review::Session::from_args();
            let bounds = session
                .as_ref()
                .map(|s| s.bounds)
                .unwrap_or_else(|| Bounds::centered(None, size(px(1160.), px(780.)), cx));
            components::load_fonts(cx);
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Speca Storyboard".into()),
                    ..Default::default()
                }),
                window_min_size: Some(size(px(820.), px(600.))),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            cx.open_window(options, move |window, cx| {
                cx.new(|cx| {
                    let mut gallery = Gallery::new(window, cx);
                    if let Some(session) = session {
                        session.restore(&mut gallery, window, cx);
                    }
                    cx.on_next_frame(window, Gallery::scan_changes);
                    gallery
                })
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
