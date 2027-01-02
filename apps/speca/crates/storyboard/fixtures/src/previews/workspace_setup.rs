use super::{Host, placeholder};
use app::{
    models::{
        fields::{ChildField, Field, Kind},
        inspector::Group,
    },
    screens::workspace_setup::{
        Branch, ConnectionError, FolderReview, InstallError, MarketplaceConnection, MarketplaceRow,
        RootType, RootTypeDetails, RootTypePicker, SetupView,
    },
};
use components::Icon;
use gpui::{AnyElement, App, Context, Div, ScrollHandle, Window, container_query, prelude::*, px};

fn review(
    view: &SetupView,
    case: usize,
    root_type: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let branch = match case {
        1 | 3 => Branch::Existing("develop"),
        2 => Branch::Editing {
            name: "checkout..draft",
            error: Some("Enter a valid branch name."),
        },
        _ => Branch::Initial("main"),
    };
    view.folder_review(
        FolderReview {
            folder: "checkout",
            branch,
            untracked_files: matches!(case, 0 | 2),
            brief_exists: case == 3,
            root_type,
        },
        window,
        cx,
    )
}

pub fn screen<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let view = SetupView::new(host.theme());
    let field = view.root_type_field(None, false, window, cx);
    let card = review(&view, 0, field.into_any_element(), window, cx);
    view.screen(card, None).into_any_element()
}

pub fn folder_review<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let view = SetupView::new(host.theme());
    let field = if host.structure() {
        placeholder("Root entity type", Icon::Type, host.theme())
            .h(px(57.))
            .into_any_element()
    } else {
        view.root_type_field(None, false, window, cx)
            .into_any_element()
    };
    view.card(review(&view, host.case(), field, window, cx))
        .into_any_element()
}

fn rows(expanded: bool, selected: bool) -> Vec<MarketplaceRow<'static>> {
    use MarketplaceRow::*;
    let mut rows = vec![
        Marketplace {
            name: "Community",
            expanded: true,
        },
        Package {
            name: "Product",
            expanded,
        },
    ];
    if expanded {
        rows.extend(["Project", "Product roadmap", "Feature"].map(|name| Type {
            name,
            selected: selected && name == "Project",
            highlighted: false,
        }));
    }
    rows.extend([
        Package {
            name: "Engineering",
            expanded: false,
        },
        Marketplace {
            name: "Internal company",
            expanded: true,
        },
        Package {
            name: "Delivery",
            expanded: false,
        },
    ]);
    rows
}

pub fn marketplace_tree<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let scroll = host.state::<ScrollHandle>(cx).read(cx).clone();
    SetupView::new(host.theme())
        .marketplace_tree(
            rows(host.case() != 1, host.case() == 2),
            &scroll,
            window,
            cx,
        )
        .into_any_element()
}

pub fn root_type_picker<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let view = SetupView::new(t);
    let empty = host.case() == 1;
    let results = if host.structure() {
        placeholder("Marketplace tree", Icon::Layers, t)
            .size_full()
            .into_any_element()
    } else {
        let scroll = host.state::<ScrollHandle>(cx).read(cx).clone();
        let items = if empty { Vec::new() } else { rows(true, false) };
        view.marketplace_tree(items, &scroll, window, cx)
            .into_any_element()
    };
    let picker = RootTypePicker {
        query: if empty { "Invoice" } else { "" },
        local: true,
        results,
        error: (host.case() == 2).then_some(InstallError {
            package: "Product",
            reason: "The package repository didn’t respond.",
        }),
    };
    container_query(move |bounds, window, cx| view.root_type_picker(picker, bounds, window, cx))
        .into_any_element()
}

pub fn root_type_details<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let view = SetupView::new(host.theme());
    let scroll = host.state::<ScrollHandle>(cx).read(cx).clone();
    let project = RootType {
        name: "Project",
        fields: vec![
            Field::new(Group::Brief, "Goal", Kind::Markdown),
            Field::new(
                Group::Content,
                "Stage",
                Kind::Choice(&["Planning", "In progress", "Done"]),
            ),
        ],
        children: vec![
            ChildField {
                name: "Next release",
                kind: Some("Release"),
                named: true,
            },
            ChildField {
                name: "Backlog",
                kind: Some("Feature"),
                named: false,
            },
            ChildField {
                name: "Initiatives",
                kind: Some("Initiative"),
                named: false,
            },
        ],
    };
    container_query(move |bounds, window, cx| {
        view.root_type_details(
            RootTypeDetails {
                marketplace: "Community",
                package: "Product",
                root_type: &project,
                selected: false,
                error: None,
            },
            &scroll,
            bounds,
            window,
            cx,
        )
    })
    .into_any_element()
}

pub fn marketplace_connection<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
) -> AnyElement {
    let view = SetupView::new(host.theme());
    let invalid = host.case() == 1;
    let data = MarketplaceConnection {
        url: if invalid {
            "team/catalog"
        } else {
            "https://git.example.com/team/marketplace.git"
        },
        name: "Team",
        error: invalid.then_some(ConnectionError::InvalidUrl),
    };
    view.card(view.connection(data, window, cx))
        .into_any_element()
}
