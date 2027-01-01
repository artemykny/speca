mod workspace_setup;

use self::workspace_setup::SetupCase;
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
    models::{branches::BranchError, inspector::Group},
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
    WorkspaceSetup(SetupCase),
    EntitySearch,
    EntityTypes,
    TypePackages,
    PackageUpdate { blocked: bool },
    GoShop,
    Inspection { failed: bool },
    MergeFailed,
    RemovalFailed,
    AfterRestart,
    UnsavedFiles,
    Refresh(Scenario),
    Propagation { external: bool },
    CurrentIteration,
    ChildActions,
    FieldDependencies { sidebar_only: bool },
}

impl View {
    pub(crate) fn build(self, theme: Theme, cx: &mut Context<WorkspaceScreen>) -> WorkspaceScreen {
        let mut sidebar = sidebar::sidebar(cx);
        if matches!(self, Self::Propagation { .. } | Self::CurrentIteration) {
            sidebar.catalog = crate::project::propagation_catalog();
        }
        if matches!(
            self,
            Self::EntityTypes | Self::TypePackages | Self::PackageUpdate { .. }
        ) {
            sidebar.catalog = sidebar
                .catalog
                .with_library(crate::project::library(matches!(
                    self,
                    Self::PackageUpdate { blocked: true }
                )))
                .with_field_references(&["Payment form", "Orders"], "Checkout", "Labels", 0xf821)
                .with_field_references(&["Orders"], "Guest checkout", "Body", 0x4abc);
        }
        if matches!(self, Self::ChildActions) {
            sidebar.catalog = sidebar.catalog.with_field_references(
                &["Orders"],
                "Guest checkout",
                "Body",
                0x4abc,
            );
        }
        if matches!(self, Self::FieldDependencies { .. }) {
            sidebar.catalog = sidebar
                .catalog
                .with_field_references(&["Payment form", "Orders"], "Checkout", "Labels", 0xf821)
                .with_field_references(&["Receipt"], "Payment form", "Status", 0x3672);
        }
        let mut app = WorkspaceScreen::new(sidebar, 0, Some(chat::client()), theme, cx);
        sidebar::populate(&app, cx);
        chat::seed_reply(&mut app, 1, cx);
        app.set_refresher(refresh::run);
        match self {
            Self::WorkspaceSetup(case) => workspace_setup::mount(case, &mut app, cx),
            Self::Workspace
            | Self::FieldDependencies {
                sidebar_only: false,
            } => {}
            Self::EntityTypes | Self::TypePackages | Self::PackageUpdate { .. } => {
                let session = app.session();
                session
                    .sidebar
                    .set_collapsed_folders(["Product/", "Design/", go::MODULE], cx);
                session.inspector.update(cx, |model, _| {
                    model.add("Orders", model.catalog().document("Guest checkout"));
                    model.save("Orders");
                });
                session.navigation.update(cx, |nav, _| {
                    *nav = Navigation::new(if matches!(self, Self::EntityTypes) {
                        &["Entity types/Feature", "Product/Checkout", "Entity types/"]
                    } else {
                        &["Entity types/", "Entity types/Feature", "Product/Checkout"]
                    });
                });
                if let Self::PackageUpdate { .. } = self {
                    app.review_package("Writing", cx);
                }
            }
            Self::EntitySearch => app.search_entities(Some("delivery"), cx),
            Self::ChildActions => {
                let session = app.session();
                session.navigation.update(cx, |nav, _| {
                    *nav = Navigation::new(&["Product/Checkout", "Product/", "Product/Cart"]);
                });
                sidebar::expand_checkout(&app, cx);
                session
                    .editor
                    .update(cx, |editor, _| editor.reveal_children("Product/Checkout"));
                session.inspector.update(cx, |model, _| {
                    model.add("Orders", model.catalog().document("Guest checkout"));
                    model.save("Orders");
                    model.set_autonomy("Cart", 2);
                });
            }
            Self::Propagation { external } => propagation(&mut app, external, cx),
            Self::CurrentIteration => {
                propagation(&mut app, false, cx);
                app.session().inspector.update(cx, |model, _| {
                    for name in ["Payment form", "Payment rules"] {
                        model.add_feedback(name, "Use “Place order” for the payment button.");
                    }
                    model.add_feedback("Delivery area", "Check pickup outside the delivery area.");
                });
                // Open directly at the first review, using the same refreshes as the live preview.
                app.set_refresher(|model, request, cx| {
                    if request.attempt == 1
                        && matches!(
                            request.name,
                            "Checkout"
                                | "Code/shop/internal/cart"
                                | "Payment rules"
                                | "Payment form"
                                | "Delivery area"
                        )
                    {
                        gpui::Task::ready(refresh::current_iteration(request))
                    } else {
                        refresh::run(model, request, cx)
                    }
                });
                app.start_propagation(cx);
            }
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
                        branches.local.get_mut(&sidebar::DELIVERY).unwrap().error =
                            Some(BranchError::Activation(
                                "Couldn’t restore your changes. They’re still in the stash.",
                            ));
                    });
                }
            }
            Self::MergeFailed | Self::RemovalFailed => {
                app.activity = Activity::Branches;
                refresh::init(&app, Scenario::MergeRecovery, cx);
                let target = sidebar::MAIN;
                if matches!(self, Self::MergeFailed) {
                    app.open_merge(
                        app.branch,
                        target,
                        Some("Wait for the Git lock to clear."),
                        cx,
                    );
                } else {
                    let source = &app.session().sidebar.repository;
                    app.session_for(target)
                        .sidebar
                        .repository
                        .update(cx, |repo, cx| {
                            let actions = repo.actions.unwrap();
                            (actions.merge)(
                                repo,
                                source.read(cx),
                                "Merge guest-checkout into main".into(),
                            )
                            .unwrap();
                        });
                    app.sidebar.branches.update(cx, |branches, _| {
                        let error = BranchError::Removal {
                            merged_into: Some(branches.local[&target].name.clone()),
                            reason: "Close the other app using its worktree.",
                        };
                        branches.local.get_mut(&app.branch).unwrap().error = Some(error);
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
            Self::RightSidebar { .. } | Self::FieldDependencies { sidebar_only: true } => app
                .set_content(move |app, window, cx| {
                    let outdated = !matches!(self, Self::RightSidebar { outdated: false });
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

fn propagation(g: &mut WorkspaceScreen, external: bool, cx: &mut Context<WorkspaceScreen>) {
    g.activity = Activity::Changes;
    g.sidebar.branches.update(cx, |branches, _| {
        let branch = branches.local.get_mut(&g.branch).unwrap();
        branch.review = &[];
        branch.completed = None;
        branch.waiting = &[];
    });
    g.session().navigation.update(cx, |nav, _| {
        *nav = Navigation::new(if external {
            &[go::CONTEXT, go::PLACE_ORDER]
        } else {
            &["Product/Cart", "Product/Checkout"]
        });
    });
    g.session().inspector.update(cx, |model, _| {
        if external {
            let mut reference = model.catalog().document(go::CONTEXT);
            reference.version -= 1;
            for (entity, _) in model.details(go::CONTEXT, true).used_by {
                model.add(entity.name, reference);
                model.save(entity.name);
            }
        } else {
            model.change(
                "Cart",
                Group::Content,
                "Summary",
                "Update the subtotal after every change. Apply discounts before calculating tax."
                    .into(),
            );
            model.save("Cart");
            model.set_autonomy("Product", 2);
            model.set_autonomy(go::MODULE, 2);
            model.add_feedback("Payment form", "Let guests pay without signing in.");
            model.add_feedback(
                "Receipt",
                "Send the receipt to the email entered at checkout.",
            );
        }
    });
    app::views::window_layout::open_propagation(g, cx);
}

/// Retain the same view across theme changes and temporary switches to another preview.
#[derive(Default)]
pub struct ExampleState {
    screen: OnceCell<Entity<WorkspaceScreen>>,
}

impl ExampleState {
    pub fn search_shortcut(
        &self,
        event: &gpui::KeyDownEvent,
        window: &mut gpui::Window,
        cx: &mut App,
    ) -> bool {
        self.screen
            .get()
            .is_some_and(|screen| screen.update(cx, |g, cx| g.search_shortcut(event, window, cx)))
    }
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
    &[
        View::RightSidebar { outdated: false },
        View::FieldDependencies { sidebar_only: true },
    ],
);

pub const WORKSPACE_SETUP: Example = Example::new(
    View::WorkspaceSetup(SetupCase::NewFolder),
    &[
        View::WorkspaceSetup(SetupCase::Git),
        View::WorkspaceSetup(SetupCase::BriefExists),
        View::WorkspaceSetup(SetupCase::BriefAppears),
        View::WorkspaceSetup(SetupCase::InstallFails),
        View::WorkspaceSetup(SetupCase::EmptyFolder),
    ],
);

pub const WORKSPACE: Example = Example::new(
    View::Workspace,
    &[
        View::FieldDependencies {
            sidebar_only: false,
        },
        View::GoShop,
        View::Inspection { failed: false },
        View::Inspection { failed: true },
        View::MergeFailed,
        View::RemovalFailed,
        View::AfterRestart,
        View::UnsavedFiles,
        View::Refresh(Scenario::Comments),
        View::Refresh(Scenario::Feedback),
        View::Refresh(Scenario::Edits),
        View::Refresh(Scenario::Code),
        View::Refresh(Scenario::Package),
        View::Refresh(Scenario::NoEdits),
        View::Refresh(Scenario::Failed),
        View::Refresh(Scenario::Blocked),
        View::Refresh(Scenario::Automatic),
        View::Propagation { external: false },
        View::Propagation { external: true },
        View::CurrentIteration,
        View::Refresh(Scenario::Conflict),
        View::ChildActions,
        View::EntitySearch,
        View::EntityTypes,
        View::TypePackages,
        View::PackageUpdate { blocked: false },
        View::PackageUpdate { blocked: true },
    ],
);
