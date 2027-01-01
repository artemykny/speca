use super::left_sidebar::{CHILD_PADDING, group_heading, meta, stack};
use crate::{
    WorkspaceScreen,
    models::inspector::{
        Details, Document,
        refresh::{Dependency, Phase},
    },
};
use components::{
    Button, ButtonSize, ButtonVariant, ContextMenu, DropdownMenu, DropdownMenuSize, Icon, Item,
    MenuItem, OverlayAlign, OverlaySide, Placement, Tooltip, UiText,
};
use gpui::{
    AnyElement, Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, relative,
};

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

pub(super) fn freshness(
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
                        .child(g.sidebar.catalog.label(doc.name))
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
        MenuItem::new(index, g.sidebar.catalog.dependency_label(source, doc.name))
            .icon(g.sidebar.catalog.icon(doc.kind, t).0)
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

enum Relation {
    DependsOn(Document, u32),
    UsedBy(Document, u32),
    Review(Dependency),
}

fn version_tip(title: String, recorded: u32, current: u32) -> Div {
    stack()
        .max_w(px(236.))
        .min_w(px(124.))
        .py(px(2.))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .pb(px(4.))
                .child(title),
        )
        .children(
            [("Recorded", recorded), ("Current", current)].map(|(label, version)| {
                div()
                    .flex()
                    .justify_between()
                    .gap(px(18.))
                    .debug_selector(move || format!("dependency-{label}-{version:04x}"))
                    .child(div().opacity(0.8).child(label))
                    .child(format!("@{version:04x}"))
            }),
        )
}

fn relation(
    g: &WorkspaceScreen,
    source: Document,
    link: Relation,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let (owner, target, version) = match link {
        Relation::DependsOn(doc, version) => (source, doc, version),
        Relation::UsedBy(doc, version) => (doc, source, version),
        Relation::Review(dep) => (source, dep.target, dep.proposed.or(dep.recorded).unwrap()),
    };
    let reverse = matches!(link, Relation::UsedBy(..));
    let related = if reverse { owner } else { target };
    let name = related.name;
    let (icon, tint) = g.sidebar.catalog.icon(related.kind, t);
    let catalog = &g.sidebar.catalog;
    let field = catalog.reference_field(owner.name, target.name);
    let label = catalog.dependency_label(owner.name, target.name);
    let unresolved = related.kind == "Unknown" || catalog.unresolved_field(owner.name, target.name);
    let destination = if reverse {
        catalog.label(name)
    } else {
        label.clone()
    };
    let mut item = Item::compact(catalog.label(name), icon, tint);
    if let Some(field) = field {
        item = item.title_suffix(
            div()
                .flex_none()
                .max_w(relative(0.5))
                .truncate()
                .text_color(t.muted_foreground)
                .when(reverse, |s| s.ml_auto().pl(px(4.)))
                .debug_selector(move || format!("relation-field-{name}"))
                .child(format!(".{field}")),
        );
    }
    if related.external_source.is_some() {
        item = item.action(Icon::Lock.render(13., t.muted_foreground));
    }
    let detail;
    let content;
    if let Relation::Review(dep) = link
        && dep.recorded != dep.proposed
    {
        let version_text = |v| meta(format!("@{v:04x}"), t);
        let change = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .debug_selector(move || format!("review-dependency-{name}"));
        let change = match (dep.recorded, dep.proposed) {
            (Some(old), Some(new)) => {
                detail = format!("Update {label} from @{old:04x} to @{new:04x}");
                change
                    .child(version_text(old))
                    .child(Icon::ArrowRight.render(13., t.muted_foreground))
                    .child(
                        version_text(new)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.foreground),
                    )
            }
            (None, Some(_)) | (Some(_), None) => {
                let (action, symbol, color) = if dep.recorded.is_none() {
                    ("Add", Icon::Plus, t.chart[2])
                } else {
                    ("Remove", Icon::Minus, t.destructive)
                };
                detail = format!("{action} dependency {label}@{version:04x}");
                change
                    .rounded(px(4.))
                    .px(px(4.))
                    .bg(color.opacity(0.13))
                    .child(symbol.render(12., color))
                    .child(version_text(version).text_color(t.foreground))
            }
            (None, None) => unreachable!(),
        };
        item = item.action(change);
        content = tip(detail.clone());
    } else if unresolved {
        detail = format!("{label} no longer exists.");
        content = tip(detail.clone());
        item = item.action(meta("Unresolved", t).text_color(t.destructive));
    } else {
        let current = match link {
            Relation::Review(dep) => dep.current,
            _ => g
                .session()
                .inspector
                .read(cx)
                .dependency_version(owner.name, target),
        };
        let title = match link {
            Relation::UsedBy(..) => format!("{destination} uses {label}"),
            _ if target.kind == "Folder" => format!("Parent · {label}"),
            _ if target.kind == "Entity type" => format!("Type definition · {label}"),
            _ => label.to_string(),
        };
        detail = format!("{title}. Recorded @{version:04x}. Current @{current:04x}.");
        content = version_tip(title, version, current);
        let version_label = meta(format!("@{version:04x}"), t)
            .debug_selector(move || format!("relation-version-{name}-{version:04x}"));
        let versions = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(6.))
            // Align field names in Used by across current and outdated references.
            .when(reverse && field.is_some(), |s| s.min_w(px(62.)))
            .when(version != current, |s| {
                s.child(
                    Icon::Warning
                        .render(14., t.chart[4])
                        .debug_selector(move || format!("relation-warning-{name}")),
                )
            })
            .child(version_label);
        item = item.action(versions);
    }
    let trigger = if unresolved {
        item.render(t)
            .id(name)
            .aria_label(format!("Unresolved reference to {label}"))
    } else {
        item.render_selectable(name, false, t)
            .aria_label(format!("Open {destination}"))
            .on_click(cx.listener(move |g, _, _, cx| {
                if reverse {
                    let path = g.sidebar.catalog.path(name).unwrap_or(name);
                    super::window_layout::open_file(g, path, cx);
                } else {
                    super::window_layout::open_dependency(g, owner.name, name, cx);
                }
            }))
    }
    .debug_selector(move || format!("relation-{name}"))
    .aria_description(detail)
    .pl(px(CHILD_PADDING));
    let tooltip = if matches!(link, Relation::DependsOn(..)) && g.can_edit(source.name, cx) {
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
        Tooltip::new(name, menu, content).for_child()
    } else {
        Tooltip::new(name, trigger, content)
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
    let inherited = if g
        .session()
        .inspector
        .read(cx)
        .inherited_independence(source)
    {
        "Inherit · Act independently"
    } else {
        "Inherit · Ask first"
    };
    let policies = [inherited, "Ask first", "Act independently"];
    let trigger = Button::new("policy", policies[selected])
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
        .aria_value(policies[selected])
        .debug_selector(|| "agent-autonomy".into())
        .child(Icon::ChevronDown.render(13., t.muted_foreground));
    let items = policies.iter().enumerate().map(|(i, &policy)| {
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
    let session = g.session();
    let review = session
        .navigation
        .read(cx)
        .review_path()
        .filter(|&path| g.sidebar.catalog.key(path) == source.name)
        .and_then(|_| session.inspector.read(cx).refreshes.get(source.name))
        .filter(|r| r.phase != Phase::Ready);
    let edit_dependencies = editable && review.is_none();
    let mut changes = String::new();
    let dependencies: Vec<_> = if let Some(r) = review {
        let dependencies = r
            .selected()
            .map_or(&r.dependencies, |revision| &revision.dependencies);
        let count = dependencies
            .iter()
            .filter(|dep| dep.recorded != dep.proposed)
            .count();
        changes = match count {
            0 => String::new(),
            1 => "1 change".to_owned(),
            _ => format!("{count} changes"),
        };
        dependencies.iter().copied().map(Relation::Review).collect()
    } else {
        data.depends_on
            .into_iter()
            .map(|(doc, version)| Relation::DependsOn(doc, version))
            .collect()
    };
    let definition = source.kind == "Entity type";
    let used_by = (!definition).then(|| {
        let items = data
            .used_by
            .into_iter()
            .map(|(doc, version)| Relation::UsedBy(doc, version))
            .collect();
        ("Used by", items, String::new(), None)
    });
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
    let inputs = ("Depends on", dependencies, changes, Some(data.available));
    for (label, items, summary, menu) in std::iter::once(inputs).chain(used_by) {
        if external && menu.is_some() && items.is_empty() {
            continue;
        }
        let expanded = g.expanded(label, true);
        let heading = group_heading(g, label, summary, expanded, cx).flex_1();
        let header = div()
            .flex()
            .items_center()
            .child(heading)
            .when_some(menu.filter(|_| edit_dependencies), |s, available| {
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
                            .map(|item| relation(g, source, item, window, cx)),
                    )
                }),
        );
    }
    if definition {
        let kind = source.name;
        let search = Button::new("search-by-type", format!("All entities of type {kind}"))
            .icon(Icon::Search)
            .icon_color(g.theme.blue())
            .variant(ButtonVariant::Link)
            .size(ButtonSize::ExtraSmall)
            .wrap(true)
            .on_click(cx.listener(move |g, _, _, cx| g.search_by_type(kind, cx)))
            .render(g.theme)
            .pl(px(CHILD_PADDING))
            .py_1()
            .gap(px(6.))
            .text_color(g.theme.blue())
            .debug_selector(|| "search-by-type".into());
        body = body.child(section(g, "Used by", search, cx));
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
        let mut data = if model.catalog().kind(name) == "Entity type" {
            model.inputs(name, outdated)
        } else {
            model.details(name, outdated)
        };
        let (status, extension) = if data.document.external_source.is_some() {
            (meta("External", t).into_any_element(), None)
        } else {
            let invalid = model.entity_problem(name);
            let status = freshness(g, invalid, data.outdated_reason.take(), window, cx);
            let extension = g
                .sidebar
                .catalog
                .custom_entity(data.document.name)
                .and_then(|ty| ty.sidebar)
                .and_then(|render| render(g, path, window, cx))
                .or(placeholder);
            (status, extension)
        };
        div()
            .id(id)
            .role(Role::Complementary)
            .aria_label(g.sidebar.catalog.label(name))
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
