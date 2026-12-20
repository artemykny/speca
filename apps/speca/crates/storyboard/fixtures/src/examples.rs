use crate::{
    Activity,
    chat::{self, ChatState},
    files, sidebar, window_layout,
};
use app::{
    WorkspaceScreen,
    views::{
        entity_view, left_sidebar, right_sidebar,
        window_layout::{active_path, open_file},
    },
};
use components::Theme;
use gpui::{AnyElement, App, AppContext, Context, Entity, IntoElement};
use std::cell::OnceCell;

pub fn file_names() -> impl Iterator<Item = &'static str> {
    files::ENTRIES
        .iter()
        .copied()
        .filter(|path| !path.ends_with('/'))
        .map(app::entities::file_name)
}

#[derive(Clone, Copy)]
pub(crate) enum View {
    AgenticChat(ChatState),
    WindowLayout { sidebars_open: bool },
    Entity(&'static str),
    Sidebar(Activity),
    RightSidebar { outdated: bool },
    Workspace,
}

impl View {
    pub(crate) fn build(self, theme: Theme, cx: &mut Context<WorkspaceScreen>) -> WorkspaceScreen {
        let sidebar = sidebar::sidebar(cx);
        let mut app = WorkspaceScreen::new(sidebar, 0, Some(chat::client()), theme, cx);
        sidebar::populate(&app, cx);
        chat::seed_reply(&mut app, 1, cx);
        match self {
            Self::Workspace => {}
            Self::AgenticChat(state) => {
                chat::init(&mut app, state, cx);
                app.set_content(chat::render);
            }
            Self::WindowLayout { sidebars_open } => {
                window_layout::init(&mut app, sidebars_open, cx);
                app.set_content(window_layout::render);
            }
            Self::Entity(path) => {
                open_file(&mut app, path, cx);
                app.set_content(move |app, window, cx| {
                    let path = active_path(app, cx).unwrap_or(path);
                    entity_view::render(app, path, window, cx)
                })
            }
            Self::Sidebar(activity) => {
                app.activity = activity;
                app.set_content(move |app, window, cx| {
                    left_sidebar::render(app, activity, window, cx)
                })
            }
            Self::RightSidebar { outdated } => app.set_content(move |app, window, cx| {
                right_sidebar::render(app, "Design/Payment form", outdated, window, cx)
            }),
        };
        app
    }
}

/// Retain the same view across theme changes and temporary switches to another preview.
#[derive(Default)]
pub struct ExampleState {
    screen: OnceCell<Entity<WorkspaceScreen>>,
}

#[derive(Clone, Copy)]
pub struct Example {
    default: View,
    variants: &'static [View],
}

impl Example {
    const fn new(default: View, variants: &'static [View]) -> Self {
        Self { default, variants }
    }

    pub const fn sidebar(activity: Activity) -> Self {
        Self::new(View::Sidebar(activity), &[])
    }

    pub fn count(self) -> usize {
        self.variants.len() + 1
    }

    pub fn render(
        self,
        state: &ExampleState,
        case: usize,
        theme: Theme,
        cx: &mut App,
    ) -> AnyElement {
        let screen = state.screen.get_or_init(|| {
            let view = if case == 0 {
                self.default
            } else {
                self.variants[case - 1]
            };
            cx.new(|cx| view.build(theme, cx).embedded())
        });
        if screen.read(cx).theme.dark != theme.dark {
            screen.update(cx, |screen, cx| {
                screen.theme = theme;
                cx.notify();
            });
        }
        screen.clone().into_any_element()
    }
}

pub const AGENTIC_CHAT: Example = Example::new(
    View::AgenticChat(ChatState::Popup),
    &[
        View::AgenticChat(ChatState::Working),
        View::AgenticChat(ChatState::Wide),
        View::AgenticChat(ChatState::Tab),
        View::AgenticChat(ChatState::Minimized),
        View::AgenticChat(ChatState::Empty),
    ],
);

pub const WINDOW_LAYOUT: Example = Example::new(
    View::WindowLayout {
        sidebars_open: true,
    },
    &[View::WindowLayout {
        sidebars_open: false,
    }],
);

pub const ENTITIES: Example = Example::new(
    View::Entity("Design/Payment form"),
    &[
        View::Entity("Product/Checkout"),
        View::Entity("Design/"),
        View::Entity("Entity types/Screen"),
        View::Entity("Design/Cart drawer"),
    ],
);

pub const RIGHT_SIDEBAR: Example = Example::new(
    View::RightSidebar { outdated: true },
    &[View::RightSidebar { outdated: false }],
);

pub const WORKSPACE: Example = Example::new(View::Workspace, &[]);
