use crate::{
    chat,
    project::{self, go},
    refresh::{self, Scenario},
    sidebar,
};
use app::{
    WorkspaceScreen,
    entities::Catalog,
    models::{branches::BranchError, inspector::Group},
    views::{
        Activity,
        agentic_chat::workspace::Mode,
        window_layout::{LEFT, Navigation, RIGHT},
    },
};
use components::Theme;
use gpui::Context;

#[derive(Clone, Copy)]
pub(crate) enum Fixture {
    AgenticChat(Mode),
    Entity(&'static str),
    Sidebar(Activity),
    FreshWorkspace,
    Workspace,
    EntityTypes,
    TypePackages,
    BlockedUpdate,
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
    FieldDependencies,
}

impl Fixture {
    fn catalog(self) -> Catalog {
        match self {
            Self::FreshWorkspace | Self::Propagation { .. } | Self::CurrentIteration => {
                project::fresh_catalog()
            }
            Self::EntityTypes | Self::TypePackages | Self::BlockedUpdate => project::catalog()
                .with_library(project::library(matches!(self, Self::BlockedUpdate)))
                .with_field_references(&["Payment form", "Orders"], "Checkout", "Labels", 0xf821)
                .with_field_references(&["Orders"], "Guest checkout", "Body", 0x4abc),
            Self::ChildActions => project::catalog().with_field_references(
                &["Orders"],
                "Guest checkout",
                "Body",
                0x4abc,
            ),
            Self::FieldDependencies => project::catalog()
                .with_field_references(&["Payment form", "Orders"], "Checkout", "Labels", 0xf821)
                .with_field_references(&["Receipt"], "Payment form", "Status", 0x3672),
            _ => project::catalog(),
        }
    }

    pub(crate) fn build(self, theme: Theme, cx: &mut Context<WorkspaceScreen>) -> WorkspaceScreen {
        let sidebar = sidebar::new(self.catalog(), cx);
        let mut app = WorkspaceScreen::new(sidebar, 0, Some(chat::client()), theme, cx);
        sidebar::populate(&app, cx);
        chat::seed_reply(&mut app, 1, cx);
        app.set_refresher(refresh::run);
        match self {
            Self::Workspace | Self::FieldDependencies | Self::FreshWorkspace => {}
            Self::EntityTypes | Self::TypePackages | Self::BlockedUpdate => {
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
                if let Self::BlockedUpdate = self {
                    app.review_package("Writing", cx);
                }
            }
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
            Self::CurrentIteration => current_iteration(&mut app, cx),
            Self::Refresh(scenario) => refresh::init(&app, scenario, cx),
            Self::AfterRestart => chat::after_restart(&mut app, cx),
            Self::UnsavedFiles => unsaved_files(&mut app, cx),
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
                if matches!(self, Self::MergeFailed) {
                    app.open_merge(
                        app.branch,
                        sidebar::MAIN,
                        Some("Wait for the Git lock to clear."),
                        cx,
                    );
                } else {
                    removal_failure(&mut app, cx);
                }
            }
            Self::GoShop => {
                app.session().navigation.update(cx, |nav, _| {
                    *nav = Navigation::new(&[go::SERVICE, go::CHECKOUT, go::MODULE]);
                });
                sidebar::focus_checkout(&app, cx);
            }
            Self::AgenticChat(mode) => {
                app.set_expanded(LEFT, false);
                app.set_expanded(RIGHT, false);
                chat::init(&mut app, mode, cx);
            }
            Self::Entity(path) => {
                app.session()
                    .navigation
                    .update(cx, |nav, _| *nav = Navigation::new(&[path]));
                app.set_expanded(LEFT, false);
                let catalog = &app.sidebar.catalog;
                let kind = catalog.kind(catalog.key(path));
                app.set_expanded(RIGHT, catalog.custom_type(kind).is_some());
            }
            Self::Sidebar(activity) => app.activity = activity,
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

fn current_iteration(app: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    propagation(app, false, cx);
    app.session().inspector.update(cx, |model, _| {
        for name in ["Payment form", "Payment rules"] {
            model.add_feedback(name, "Use “Place order” for the payment button.");
        }
        model.add_feedback("Delivery area", "Check pickup outside the delivery area.");
    });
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

fn unsaved_files(app: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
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

fn removal_failure(app: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    let target = sidebar::MAIN;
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
