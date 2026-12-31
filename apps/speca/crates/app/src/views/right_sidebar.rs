use super::left_sidebar::{CHILD_PADDING, group_heading, meta, stack};
use crate::{
    WorkspaceScreen,
    entities::file_name,
    models::{
        fields,
        inspector::{Details, Document},
    },
};
use components::{
    Button, ButtonSize, ButtonVariant, ContextMenu, DropdownMenu, DropdownMenuSize, Icon, Item,
    MenuItem, OverlayAlign, OverlaySide, Placement, Tooltip, UiText,
};
use gpui::{AnyElement, Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px};

const POLICIES: [&str; 3] = ["Inherit · Ask first", "Ask first", "Act independently"];

/// Custom entity sections use the inspector's disclosure and spacing.
pub fn section(
    g: &WorkspaceScreen,
    label: &'static str,
    content: impl IntoElement,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let expanded = g.expanded(label, true);
    stack()
        .id(label)
        .role(Role::Group)
        .aria_label(label)
        .child(group_heading(g, label, "", expanded, cx))
        .when(expanded, |s| s.child(content))
}

fn tip(text: String) -> Div {
    div().max_w(px(174.)).child(text)
}

fn freshness(
    g: &WorkspaceScreen,
    invalid_reason: Option<String>,
    outdated_reason: Option<String>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let (status, icon, tint, reason) = match (invalid_reason, outdated_reason) {
        (Some(reason), _) => ("Invalid", Icon::XCircle, t.destructive, reason),
        (_, Some(reason)) => ("Outdated", Icon::Warning, t.chart[4], reason),
        (None, None) => (
            "Fresh",
            Icon::CheckCircle,
            t.chart[2],
            "All dependencies are current.".into(),
        ),
    };
    let indicator = div()
        .id("freshness")
        .role(Role::Status)
        .tab_index(0)
        .aria_label(status)
        .aria_description(reason.clone())
        .debug_selector(move || format!("status-{status}"))
        .flex()
        .items_center()
        .gap(px(4.))
        .rounded(px(4.))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(1.)]))
        .child(icon.render(13., tint))
        .child(meta(status, t));
    Tooltip::new("freshness-tip", indicator, tip(reason))
        .render(t, window, cx)
        .into_any_element()
}

fn identity(g: &WorkspaceScreen, doc: Document, status: AnyElement) -> Div {
    let t = g.theme;
    let (symbol, tint) = g.sidebar.catalog.icon(doc.kind, t);
    stack()
        .px(px(12.))
        .pt(px(12.))
        .pb(px(8.))
        .gap(px(3.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(symbol.render(16., tint))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(file_name(doc.name))
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(meta(format!("@{:04x}", doc.version), t)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .pl(px(22.))
                .gap(px(4.))
                .child(meta(doc.kind, t).flex_1())
                .child(status),
        )
}

fn add_dependency(
    g: &WorkspaceScreen,
    source: &'static str,
    available: Vec<Document>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let trigger = Button::new("add-dependency", "Add dependency")
        .size(ButtonSize::IconExtraSmall)
        .variant(ButtonVariant::Ghost)
        .icon(Icon::Plus)
        .icon_color(t.muted_foreground)
        .disabled(available.is_empty())
        .popup_trigger()
        .render(t)
        .debug_selector(|| "add-dependency".into());
    if available.is_empty() {
        return trigger;
    }
    let items = available.iter().enumerate().map(|(index, &doc)| {
        MenuItem::new(index, file_name(doc.name)).icon(g.sidebar.catalog.icon(doc.kind, t).0)
    });
    DropdownMenu::new("available-dependencies", trigger, items)
        .size(DropdownMenuSize::Small)
        .placement(Placement {
            align: OverlayAlign::End,
            ..Placement::new(OverlaySide::Bottom)
        })
        .on_select(cx.listener(move |g, index: &usize, _, cx| {
            let target = available[*index];
            g.session()
                .inspector
                .update(cx, |state, _| state.add(source, target));
            g.set_expanded("Depends on", true);
            cx.notify();
        }))
        .render(t, window, cx)
}

fn relation(
    g: &WorkspaceScreen,
    source: Document,
    (related, recorded): (Document, u32),
    dependency: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let name = related.name;
    // Built-in types have a catalog name but no entry in the file tree.
    let path = g.sidebar.catalog.path(name).unwrap_or(name);
    let (icon, tint) = g.sidebar.catalog.icon(related.kind, t);
    let version = if dependency {
        recorded
    } else {
        related.version
    };
    let stale = dependency && version != related.version;
    let detail = match related.kind {
        _ if !dependency => format!("{name} uses {}@{recorded:04x}", source.name),
        "Folder" => format!("Parent · {name}@{version:04x}"),
        "Entity type" => format!("Type definition · {name}@{version:04x}"),
        _ => format!("Uses @{version:04x} · Current @{:04x}", related.version),
    };
    let mut item = Item::compact(file_name(name), icon, tint);
    if related.external_source.is_some() {
        item = item.action(Icon::Lock.render(13., t.muted_foreground));
    }
    if stale {
        item = item.action(Icon::Warning.render(14., t.chart[4]));
    }
    let trigger = item
        .action(meta(format!("@{version:04x}"), t))
        .render_selectable(name, false, t)
        .debug_selector(move || format!("relation-{name}"))
        .aria_label(format!("Open {name}"))
        .aria_description(detail.clone())
        .pl(px(CHILD_PADDING))
        .on_click(cx.listener(move |g, _, _, cx| super::window_layout::open_file(g, path, cx)));
    let tooltip = if dependency && g.can_edit(source.name, cx) {
        let menu = ContextMenu::new(
            ("dependency".into(), name),
            trigger,
            [MenuItem::new(0, "Remove dependency").destructive(true)],
        )
        .size(DropdownMenuSize::Small)
        .on_select(cx.listener(move |g, _, _, cx| {
            g.session()
                .inspector
                .update(cx, |state, _| state.remove(source.name, name));
            cx.notify();
        }))
        .render(t, window, cx)
        .w_full();
        Tooltip::new(name, menu, tip(detail)).for_child()
    } else {
        Tooltip::new(name, trigger, tip(detail))
    };
    tooltip.render(t, window, cx)
}

fn autonomy(
    g: &WorkspaceScreen,
    source: &'static str,
    selected: usize,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let trigger = Button::new("policy", POLICIES[selected])
        .aria_label("Agent autonomy")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .popup_trigger()
        .render(t)
        .flex_shrink_1()
        .min_w_0()
        .h(px(26.))
        .px(px(5.))
        .font_weight(FontWeight::NORMAL)
        .aria_value(POLICIES[selected])
        .debug_selector(|| "agent-autonomy".into())
        .child(Icon::ChevronDown.render(13., t.muted_foreground));
    let items = POLICIES.iter().enumerate().map(|(i, &policy)| {
        let item = MenuItem::new(i, policy);
        if selected == i {
            item.icon(Icon::CheckRegular)
        } else {
            item.inset(true)
        }
    });
    let menu = DropdownMenu::new("autonomy", trigger, items)
        .size(DropdownMenuSize::Small)
        .placement(Placement {
            align: OverlayAlign::End,
            ..Placement::new(OverlaySide::Bottom)
        })
        .on_select(cx.listener(move |g, index: &usize, _, cx| {
            g.session().inspector.update(cx, |state, _| {
                state.set_autonomy(source, *index);
            });
            cx.notify();
        }))
        .render(t, window, cx)
        .min_w_0();
    div()
        .flex()
        .items_center()
        .pl(px(6.))
        .gap(px(4.))
        .child(meta("Autonomy", t).text_size(px(12.)).flex_none())
        .child(menu.ml_auto())
}

fn details(
    g: &WorkspaceScreen,
    data: Details,
    extension: Option<AnyElement>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let source = data.document;
    let external = source.external_source.is_some();
    let editable = g.can_edit(source.name, cx);
    let mut body = stack()
        .gap(px(8.))
        .when_some(extension, |s, extension| {
            s.child(
                stack()
                    .id("entity-extension")
                    .debug_selector(|| "sidebar-extension".into())
                    .child(extension)
                    .pb(px(10.))
                    .border_b_1()
                    .border_color(g.theme.border),
            )
        })
        .when(editable, |s| {
            s.child(autonomy(g, source.name, data.autonomy, window, cx))
        });
    for (label, items, menu) in [
        ("Depends on", data.depends_on, Some(data.available)),
        ("Used by", data.used_by, None),
    ] {
        let dependencies = menu.is_some();
        if external && dependencies && items.is_empty() {
            continue;
        }
        let expanded = g.expanded(label, true);
        let heading = group_heading(g, label, "", expanded, cx).flex_1();
        let header = div()
            .flex()
            .items_center()
            .child(heading)
            .when_some(menu.filter(|_| editable), |s, available| {
                s.child(add_dependency(g, source.name, available, window, cx))
            });
        body = body.child(
            stack()
                .id(label)
                .role(Role::Group)
                .aria_label(label)
                .child(header)
                .when(expanded, |s| {
                    s.when(items.is_empty(), |s| {
                        s.child(
                            meta("None", g.theme)
                                .pl(px(CHILD_PADDING))
                                .line_height(px(22.)),
                        )
                    })
                    .children(
                        items
                            .into_iter()
                            .map(|item| relation(g, source, item, dependencies, window, cx)),
                    )
                }),
        );
    }
    div()
        .id("entity-details")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(px(6.))
        .py(px(6.))
        .child(body)
}

pub(crate) fn panel(
    g: &WorkspaceScreen,
    path: &'static str,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    sidebar(g, path, true, None, window, cx)
        .debug_selector(|| "right-sidebar".into())
        .into_any_element()
}

fn sidebar(
    g: &WorkspaceScreen,
    path: &'static str,
    outdated: bool,
    placeholder: Option<AnyElement>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let name = g.sidebar.catalog.key(path);
    let id = ("right-sidebar".into(), path);
    window.with_element_namespace(id.clone(), |window| {
        let model = g.session().inspector.read(cx);
        let mut data = model.details(name, outdated);
        let (status, extension) = if data.document.external_source.is_some() {
            (meta("External", t).into_any_element(), None)
        } else {
            let invalid = fields::first_problem(&fields::values(name, model), model.catalog());
            let status = freshness(g, invalid, data.outdated_reason.take(), window, cx);
            let extension = g
                .sidebar
                .catalog
                .custom_type(data.document.kind)
                .and_then(|ty| ty.sidebar)
                .and_then(|render| render(g, path, window, cx))
                .or(placeholder);
            (status, extension)
        };
        div()
            .id(id)
            .role(Role::Complementary)
            .aria_label(file_name(name))
            .size_full()
            .flex()
            .flex_col()
            .bg(t.sidebar)
            .text_color(t.foreground)
            .compact_text()
            .child(identity(g, data.document, status))
            .child(details(g, data, extension, window, cx))
    })
}

pub fn render(
    g: &WorkspaceScreen,
    path: &'static str,
    outdated: bool,
    placeholder: Option<AnyElement>,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    div()
        .size_full()
        .debug_selector(|| "sidebar-Right sidebar".into())
        .child(
            sidebar(g, path, outdated, placeholder, window, cx)
                .debug_selector(|| "sidebar-navigation".into()),
        )
        .into_any_element()
}
