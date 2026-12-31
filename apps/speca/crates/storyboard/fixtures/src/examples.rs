use crate::{
    Activity,
    chat::{self, ChatState},
    files,
    project::go,
    refresh::{self, Scenario},
    sidebar, window_layout,
};
use app::{
    WorkspaceScreen,
    models::inspector::Group,
    views::{
        entity_view, left_sidebar, right_sidebar,
        window_layout::{Navigation, active_path, entity_tabs, open_file},
    },
};
use components::{Icon, Theme, UiText};
use gpui::{AnyElement, App, AppContext, Context, Entity, div, prelude::*, px, relative};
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
    GoShop,
    Inspection { failed: bool },
    AfterRestart,
    UnsavedFiles,
    Refresh(Scenario),
}

impl View {
    pub(crate) fn build(self, theme: Theme, cx: &mut Context<WorkspaceScreen>) -> WorkspaceScreen {
        let sidebar = sidebar::sidebar(cx);
        let mut app = WorkspaceScreen::new(sidebar, 0, Some(chat::client()), theme, cx);
        sidebar::populate(&app, cx);
        chat::seed_reply(&mut app, 1, cx);
        app.set_refresher(refresh::run);
        match self {
            Self::Workspace => {}
            Self::Refresh(scenario) => refresh::init(&app, scenario, cx),
            Self::AfterRestart => chat::after_restart(&mut app, cx),
            Self::UnsavedFiles => {
                app.activity = Activity::Changes;
                let session = app.session();
                session.navigation.update(cx, |nav, _| {
                    *nav = Navigation::new(&[
                        "Design/Payment form",
                        "Design/Cart drawer",
                        "Design/Receipt",
                    ]);
                });
                session.inspector.update(cx, |model, _| {
                    for (name, action) in [
                        ("Payment form", "Place order"),
                        ("Cart drawer", "Review cart"),
                        ("Receipt", "Track order"),
                    ] {
                        model.change(name, Group::Content, "Primary action", action.into());
                    }
                    model.change("Cart drawer", Group::Content, "Status", "Draft".into());
                });
            }
            Self::Inspection { failed } => {
                app.branch = sidebar::DELIVERY;
                app.activity = Activity::Branches;
                if failed {
                    app.sidebar.branches.update(cx, |branches, _| {
                        branches
                            .local
                            .get_mut(&sidebar::DELIVERY)
                            .unwrap()
                            .activation_error =
                            Some("Couldn’t restore your changes. They’re still in the stash.");
                    });
                }
            }
            Self::GoShop => {
                app.session().navigation.update(cx, |nav, _| {
                    *nav = Navigation::new(&[go::SERVICE, go::CHECKOUT, go::MODULE]);
                });
                sidebar::focus_checkout(&app, cx);
            }
            Self::AgenticChat(state) => {
                chat::init(&mut app, state, cx);
                app.set_content(chat::render);
            }
            Self::WindowLayout { sidebars_open } => {
                window_layout::init(&mut app, sidebars_open, cx);
                app.set_content(window_layout::render);
            }
            Self::Entity(path) => {
                let catalog = &app.sidebar.catalog;
                let tabbed = catalog
                    .custom_type(catalog.kind(catalog.key(path)))
                    .is_some();
                if tabbed {
                    app.session()
                        .navigation
                        .update(cx, |nav, _| *nav = Navigation::new(&[path]));
                } else {
                    open_file(&mut app, path, cx);
                }
                app.set_content(move |app, window, cx| {
                    let path = active_path(app, cx).unwrap_or(path);
                    let panel = entity_view::render(app, path, window, cx);
                    if !tabbed {
                        return panel;
                    }
                    let sidebar = right_sidebar::render(app, path, true, None, window, cx);
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .children(entity_tabs(app, cx))
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .min_h_0()
                                .child(div().flex_1().min_w_0().overflow_hidden().child(panel))
                                .child(
                                    div()
                                        .w(relative(0.26))
                                        .min_w(px(220.))
                                        .max_w(px(320.))
                                        .border_l_1()
                                        .border_color(app.theme.border)
                                        .child(sidebar),
                                ),
                        )
                        .into_any_element()
                })
            }
            Self::Sidebar(activity) => {
                app.activity = activity;
                app.set_content(move |app, window, cx| {
                    left_sidebar::render(app, activity, window, cx)
                })
            }
            Self::RightSidebar { outdated } => app.set_content(move |app, window, cx| {
                let t = app.theme;
                let placeholder = div()
                    .h(px(66.))
                    .mx(px(6.))
                    .rounded(px(7.))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.muted.opacity(0.5))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.))
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child(Icon::Layers.render(14., t.muted_foreground))
                    .child("Extension point")
                    .debug_selector(|| "extension-placeholder".into())
                    .into_any_element();
                right_sidebar::render(
                    app,
                    active_path(app, cx).unwrap_or("Design/Payment form"),
                    outdated,
                    Some(placeholder),
                    window,
                    cx,
                )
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
        View::Entity(go::MODULE),
        View::Entity(go::CHECKOUT),
        View::Entity(go::SERVICE),
        View::Entity("Code/shop/internal/checkout/service.go/Service"),
        View::Entity("Code/shop/internal/checkout/payment.go/PaymentGateway"),
        View::Entity("Code/shop/internal/checkout/service.go/NewService"),
        View::Entity(go::PLACE_ORDER),
        View::Entity(go::RETRY_TEST),
        View::Entity(go::CONTEXT),
    ],
);

pub const RIGHT_SIDEBAR: Example = Example::new(
    View::RightSidebar { outdated: true },
    &[View::RightSidebar { outdated: false }],
);

pub const WORKSPACE: Example = Example::new(
    View::Workspace,
    &[
        View::GoShop,
        View::Inspection { failed: false },
        View::Inspection { failed: true },
        View::AfterRestart,
        View::UnsavedFiles,
        View::Refresh(Scenario::Feedback),
        View::Refresh(Scenario::Edits),
        View::Refresh(Scenario::Code),
        View::Refresh(Scenario::Package),
        View::Refresh(Scenario::NoEdits),
        View::Refresh(Scenario::Failed),
        View::Refresh(Scenario::Blocked),
        View::Refresh(Scenario::Automatic),
    ],
);
