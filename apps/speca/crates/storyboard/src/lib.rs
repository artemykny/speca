//! A GPUI gallery for interactive stories. Implement [`Catalog`] and call [`run`]
//! to open a window. A [`Project`] enables source tracking, comparisons and rebuilds.
//! Run the included catalog with `cargo run -p storyboard --example counter`.

mod catalog;
#[doc(hidden)]
pub mod component;
mod host;
mod picker;
mod preview;
mod review;
mod scenario;
mod sidebar;
#[cfg(feature = "snapshot")]
mod snapshot;
mod stage;
#[cfg(test)]
mod tests;
mod theme;

pub use catalog::{
    Choices, Control, Example, RenderStory, Scenario, Section, Story, StoryState, composition_name,
};
pub use component::options;
pub use host::Host;
pub use review::{Baseline, Changes, Project};
pub use theme::{Choice, InputField, Listener, SizeMenu, Symbol, Theme, Widgets};

use gpui::{
    AnyElement, App, Bounds, Context, FocusHandle, Hsla, KeyDownEvent, Pixels, QuitMode,
    ScrollHandle, Size, TaskExt, TitlebarOptions, Window, WindowAppearance, WindowBounds,
    WindowOptions, div, prelude::*, px, size,
};
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

/// One application's ordered stories, appearance and optional review integration.
pub trait Catalog: Sized + 'static {
    /// Use `()` to omit story icons.
    type Icon: Copy + Sync;
    /// Use [`Gallery<Self>`] when there is no separate committed catalog.
    type Before: Baseline;
    /// A nonempty list in sidebar order. Each story needs a unique name.
    const STORIES: &'static [Story<Self>];
    const DEFAULT: &'static Story<Self> = &Self::STORIES[0];
    const TITLE: &'static str = "Storyboard";
    const PROJECT: Option<Project<'static>> = None;

    fn icon(_icon: Self::Icon, _size: f32, _color: Hsla) -> AnyElement {
        gpui::Empty.into_any_element()
    }

    fn theme(dark: bool) -> Theme {
        Theme::new(dark)
    }

    /// Load shared assets before rendering the first window or snapshot.
    fn init(_cx: &App) {}

    /// Return the clipboard prefix and the path shown in the inspector.
    /// Return `None` to skip elements outside the catalog's sources.
    fn source_path(file: &str) -> Option<(&'static str, &str)> {
        Some(("", file))
    }
}

/// The GPUI view that hosts a catalog and its current [`StoryState`].
pub struct Gallery<C: Catalog> {
    pub story: StoryState<C>,
    pub theme: Theme,
    pub grid: bool,
    pub structure: bool,
    pub expanded: bool,
    map_open: bool,
    show_sidebar: bool,
    show_actions: bool,
    last_story: HashMap<Section, &'static Story<C>>,
    tree: OnceCell<sidebar::Tree<C>>,
    collapsed: HashSet<sidebar::Branch>,
    focus: FocusHandle,
    search: FocusHandle,
    query: String,
    changed_only: bool,
    changes: review::Changes,
    build_status: review::BuildStatus,
    story_list: ScrollHandle,
    pub preview_size: Size<Option<Pixels>>,
    preview_scroll: ScrollHandle,
    review: Option<review::Review<C>>,
    picking: bool,
    picked: Option<picker::Target>,
    stage_only: bool,
}

impl<C: Catalog> Gallery<C> {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        picker::install::<C>(cx);
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let mut gallery = Self::for_story(C::DEFAULT, 0, dark, cx);
        gallery.stage_only = false;
        window.focus(&gallery.focus, cx);
        // A preview can remove the focused element, e.g. after loading a sample.
        cx.on_focus_lost(window, |gallery, window, cx| {
            window.focus(&gallery.focus, cx);
        })
        .detach();
        gallery
    }

    fn for_story(story: &'static Story<C>, case: usize, dark: bool, cx: &App) -> Self {
        Self {
            story: StoryState::new(story, case),
            theme: C::theme(dark),
            grid: false,
            structure: false,
            expanded: false,
            map_open: false,
            show_sidebar: true,
            show_actions: false,
            last_story: HashMap::new(),
            tree: OnceCell::new(),
            collapsed: HashSet::new(),
            focus: cx.focus_handle(),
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
            stage_only: true,
        }
    }

    pub fn changes(&self) -> &Changes {
        &self.changes
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_dark(&mut self, dark: bool) {
        self.theme = C::theme(dark);
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let command = key.modifiers.platform || key.modifiers.control;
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
            "escape" if self.map_open => self.map_open = false,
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

impl<C: Catalog> gpui::Focusable for Gallery<C> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl<C: Catalog> Render for Gallery<C> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.stage_only {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .bg(self.theme.background)
                .text_color(self.theme.foreground)
                .text_size(px(14.))
                .line_height(px(20.))
                .child(self.stage(window, cx))
                .into_any_element();
        }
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
            .child(self.preview(window, cx))
            .into_any_element()
    }
}

/// Launch the native viewer for a catalog.
pub fn run<C: Catalog>() -> anyhow::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--snapshot") {
        #[cfg(feature = "snapshot")]
        return snapshot::run::<C>();
        #[cfg(not(feature = "snapshot"))]
        anyhow::bail!("Enable the snapshot feature to compare previews.");
    }
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let session = review::Session::from_args();
            let bounds = session
                .as_ref()
                .map(|s| s.bounds)
                .unwrap_or_else(|| Bounds::centered(None, size(px(1160.), px(780.)), cx));
            C::init(cx);
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(C::TITLE.into()),
                    ..Default::default()
                }),
                window_min_size: Some(size(px(820.), px(600.))),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            cx.open_window(options, move |window, cx| {
                cx.new(|cx| {
                    let mut gallery = Gallery::<C>::new(window, cx);
                    if let Some(session) = session {
                        session.restore(&mut gallery, window, cx);
                    }
                    if C::PROJECT.is_some() {
                        cx.on_next_frame(window, Gallery::scan_changes);
                    }
                    gallery
                })
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    Ok(())
}
