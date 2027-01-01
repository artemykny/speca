mod repository;

use crate::project::go;
use app::{
    WorkspaceScreen,
    models::branches::{Branch, Branches},
    views::left_sidebar::Sidebar,
};
use gpui::{App, Context};

pub(crate) const MAIN: usize = 3;
pub(crate) const DELIVERY: usize = 4;

pub(crate) fn sidebar(cx: &mut App) -> Sidebar {
    let samples = [
        Branch {
            tabs: &["Design/Payment form", "Product/Checkout", "Design/Receipt"],
            review: &[
                ("Payment form", "Guest payment fields"),
                ("Cart drawer", "Guest checkout link"),
            ],
            completed: Some(("Checkout", "Guest orders approved")),
            waiting: &[("Receipt", "Payment form"), ("Order emails", "Receipt")],
            ..Branch::new("guest-checkout", true)
        },
        Branch {
            tabs: &["Product/Cart", "Design/Cart drawer"],
            ..Branch::new("saved-carts", true)
        },
        Branch {
            tabs: &["Product/Emails/Order emails", "Product/Orders"],
            completed: Some(("Order emails", "Added the order summary")),
            ..Branch::new("order-emails", true)
        },
        Branch {
            tabs: &["Product/Checkout"],
            ..Branch::new("main", false)
        },
        Branch {
            tabs: &["Design/Payment form", "Product/Checkout/Delivery options"],
            ..Branch::new("delivery-estimates", false)
        },
    ];

    let branches = Branches::new(MAIN, samples.into_iter().enumerate().collect());
    Sidebar::new(branches, crate::project::catalog(), cx)
}

pub(crate) fn populate(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    repository::populate(g, cx);
    for (id, _) in g.sidebar.branches(cx) {
        g.session_for(id).sidebar.set_collapsed_folders(
            [
                "Product/Checkout",
                "Product/Emails/",
                "Design/Payment form",
                go::MODULE,
            ]
            .into_iter()
            .chain(collapsed(g)),
            cx,
        );
    }
}

fn collapsed(g: &WorkspaceScreen) -> impl Iterator<Item = &'static str> {
    let catalog = &g.sidebar.catalog;
    catalog.entries.iter().copied().filter(|&p| {
        matches!(
            p,
            "Entity types/" | "Entity types/Go code" | "Code/shop/cmd/"
        ) || matches!(
            catalog.kind(catalog.key(p)),
            "Go package" | "Go source file"
        )
    })
}

pub(crate) fn focus_checkout(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    g.session().sidebar.set_collapsed_folders(
        ["Product/", "Design/"]
            .into_iter()
            .chain(collapsed(g).filter(|&p| p != go::CHECKOUT && p != go::SERVICE)),
        cx,
    );
}

pub(crate) fn expand_checkout(g: &WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    g.session().sidebar.set_collapsed_folders(
        ["Product/Emails/", "Design/", go::MODULE]
            .into_iter()
            .chain(collapsed(g)),
        cx,
    );
}
