use super::{
    super::{left_sidebar::group_heading, window_layout},
    Action, Autonomy, Entry, Handler, Inspector, Reference, References, Status, Version,
    section_with,
};
use crate::{
    WorkspaceScreen,
    models::inspector::{
        Document,
        refresh::{Dependency, Phase},
    },
};
use components::MenuItem;
use gpui::{AnyElement, Context, Div, Stateful, Window, prelude::*};
use std::rc::Rc;

/// Custom entity sections use the inspector's disclosure and spacing.
pub fn section(
    g: &WorkspaceScreen,
    label: &'static str,
    content: impl IntoElement,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let expanded = g.expanded(label, true);
    let heading = group_heading(g, label, "", expanded, cx);
    section_with(label, expanded, content, heading)
}

fn proposed_version(dep: &Dependency) -> Version {
    match (dep.recorded, dep.proposed) {
        (Some(old), Some(new)) if old != new => Version::Updated { old, new },
        (Some(recorded), Some(_)) => Version::Recorded {
            recorded,
            current: dep.current,
        },
        (None, Some(value)) => Version::Added(value),
        (Some(value), None) => Version::Removed(value),
        (None, None) => unreachable!("a dependency needs at least one version"),
    }
}

fn actions(
    source: &'static str,
    available: Vec<Document>,
    cx: &Context<WorkspaceScreen>,
) -> Handler {
    Rc::new(cx.listener(move |g, action: &Action, _, cx| {
        match *action {
            Action::Expand(label, expanded) => g.set_expanded(label, expanded),
            Action::Autonomy(index) => g.session().inspector.update(cx, |state, _| {
                state.set_autonomy(source, index);
            }),
            Action::Add(index) => {
                let target = available[index];
                g.session()
                    .inspector
                    .update(cx, |state, _| state.add(source, target));
                g.set_expanded("Depends on", true);
            }
            Action::Remove(name) => {
                g.session()
                    .inspector
                    .update(cx, |state, _| state.remove(source, name));
            }
            Action::OpenDependency(name) => {
                return window_layout::open_dependency(g, source, name, cx);
            }
            Action::OpenOwner(name) => {
                let path = g.sidebar.catalog.path(name).unwrap_or(name);
                return window_layout::open_file(g, path, cx);
            }
            Action::SearchByType => return g.search_by_type(source, cx),
        }
        cx.notify();
    }))
}

pub(crate) fn panel(
    g: &WorkspaceScreen,
    path: &'static str,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let name = catalog.key(path);
    let id = ("right-sidebar".into(), path);
    window.with_element_namespace(id.clone(), |window| {
        let session = g.session();
        let model = session.inspector.read(cx);
        let data = if catalog.kind(name) == "Entity type" {
            model.inputs(name, true)
        } else {
            model.details(name, true)
        };
        let source = data.document;
        let editable = g.can_edit(name, cx);
        let review = session
            .navigation
            .read(cx)
            .review_path()
            .filter(|&path| catalog.key(path) == name)
            .and_then(|_| model.refreshes.get(name))
            .filter(|r| r.phase != Phase::Ready);
        let entry = |doc: Document| Entry {
            name: doc.name,
            label: catalog.label(doc.name),
            kind: doc.kind,
            icon: catalog.icon(doc.kind, t),
            external: doc.external_source.is_some(),
        };
        let reference = |owner: Document, target: Document, version| {
            let related = if owner.name == name { target } else { owner };
            Reference {
                entity: entry(related),
                version,
                field: catalog.reference_field(owner.name, target.name),
                unresolved: related.kind == "Unknown"
                    || catalog.unresolved_field(owner.name, target.name),
            }
        };
        let recorded = |owner: Document, target: Document, recorded| {
            let current = model.dependency_version(owner.name, target);
            reference(owner, target, Version::Recorded { recorded, current })
        };
        let dependencies = if let Some(review) = review {
            review
                .selected()
                .map_or(&review.dependencies, |revision| &revision.dependencies)
                .iter()
                .map(|dep| reference(source, dep.target, proposed_version(dep)))
                .collect()
        } else {
            data.depends_on
                .into_iter()
                .map(|(doc, version)| recorded(source, doc, version))
                .collect()
        };
        let available = (editable && review.is_none()).then(|| {
            data.available
                .iter()
                .enumerate()
                .map(|(index, doc)| {
                    MenuItem::new(index, catalog.dependency_label(name, doc.name))
                        .icon(catalog.icon(doc.kind, t).0)
                })
                .collect()
        });
        let (status, custom) = if source.external_source.is_some() {
            (Status::External, None)
        } else {
            let status = Status::from_reasons(model.entity_problem(name), data.outdated_reason);
            let custom = catalog.custom_entity(name).and_then(|ty| ty.sidebar);
            (status, custom)
        };
        let mut inspector = Inspector {
            entity: entry(source),
            version: source.version,
            status,
            extension: None,
            autonomy: editable.then(|| Autonomy {
                selected: data.autonomy,
                inherited_independence: model.inherited_independence(name),
            }),
            depends_on: References {
                rows: dependencies,
                expanded: g.expanded("Depends on", true),
            },
            used_by: References {
                rows: data
                    .used_by
                    .into_iter()
                    .map(|(doc, version)| recorded(doc, source, version))
                    .collect(),
                expanded: g.expanded("Used by", true),
            },
            available,
        };
        inspector.extension = custom.and_then(|render| render(g, path, window, cx));
        let action = actions(name, data.available, cx);
        inspector
            .render_with(id.into(), t, Some(action), window, cx)
            .into_any_element()
    })
}
