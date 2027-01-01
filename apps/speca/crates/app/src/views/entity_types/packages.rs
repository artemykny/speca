use super::{
    Cx, Draft, Name, action, column, count, heading, input, muted, notice, open_file, row, show,
};
use crate::{
    WorkspaceScreen,
    models::inspector::types::{Package, Release, Source},
};
use components::{ButtonVariant, Collapsible, Dialog, Field, Icon, Item, Label, Select};
use gpui::{Div, FontWeight, Stateful, Window, prelude::*, px};

pub(in crate::views) fn packages(g: &WorkspaceScreen, cx: &Cx) -> Div {
    let catalog = &g.sidebar.catalog;
    let library = &catalog.library;
    let t = g.theme;
    let editable = g.can_edit(catalog.key(library.root), cx);
    if let Some(name) = g.session().type_editor.reviewing
        && let Some(release) = library.remote(name)
    {
        return super::review::package(release, g, cx);
    }
    let header = row()
        .flex_wrap()
        .child(heading("Packages").mr_auto())
        .when(editable, |s| {
            s.child(
                action("create-package", "New package", Icon::Plus)
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|g, _, _, cx| {
                        show(
                            g,
                            Draft::Create {
                                existing: None,
                                package: String::new(),
                                ty: String::new(),
                            },
                            cx,
                        )
                    }))
                    .render(t)
                    .debug_selector(|| "create-package".into()),
            )
            .child(
                action("install-package", "Install", Icon::DownloadSimple)
                    .variant(ButtonVariant::Default)
                    .on_click(
                        cx.listener(|g, _, _, cx| show(g, Draft::Install(Install::default()), cx)),
                    )
                    .render(t)
                    .debug_selector(|| "install-package".into()),
            )
        });
    column()
        .gap(px(16.))
        .child(header)
        .children(notice(library.root, g, cx))
        .children(library.packages.iter().map(|p| package(p, editable, g, cx)))
}

fn package(package: &Package, editable: bool, g: &WorkspaceScreen, cx: &Cx) -> Stateful<Div> {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let library = &catalog.library;
    let name = package.name;
    let id = format!("package-{name}");
    let expanded = g.expanded(&id, package.source != Source::Plugin);
    let toggle = Collapsible::new(name, name, expanded)
        .on_change(cx.listener(move |g, open: &bool, _, cx| {
            g.set_expanded(&id, *open);
            cx.notify();
        }))
        .render_compact_trigger(t)
        .px_0()
        .font_weight(FontWeight::SEMIBOLD)
        .debug_selector(move || format!("package-{name}"));
    let mut header = row()
        .flex_wrap()
        .pb_1()
        .border_b_1()
        .border_color(t.border)
        .child(toggle)
        .child(muted(package.origin(), t).mr_auto());
    let mut details = column().gap_1();
    match package.source {
        Source::Local => {
            if editable {
                header = header.child(
                    action("new-type", "New type", Icon::Plus)
                        .aria_label(format!("Add type to {name}"))
                        .on_click(cx.listener(move |g, _, _, cx| {
                            show(
                                g,
                                Draft::Create {
                                    existing: Some(name),
                                    package: name.into(),
                                    ty: String::new(),
                                },
                                cx,
                            )
                        }))
                        .render(t)
                        .debug_selector(move || format!("new-type-{name}")),
                );
            }
        }
        Source::Git {
            repository,
            path,
            revision,
        } => {
            details = details.child(muted(format!("{repository} / {path}  @{revision}"), t));
            if let Some(release) = library.remote(name) {
                if release.package.source == package.source {
                    header = header.child(muted("Up to date", t));
                } else if editable {
                    header = header.child(
                        action("review-update", "Review update", Icon::ArrowClockwise)
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(move |g, _, _, cx| g.review_package(name, cx)))
                            .render(t)
                            .debug_selector(move || format!("update-{name}")),
                    );
                }
            }
        }
        Source::Plugin => (),
    }
    let dependencies = library.dependencies(package);
    if !dependencies.is_empty() {
        details = details.child(muted(format!("Uses {}", dependencies.join(", ")), t));
    }
    let model = g.session().inspector.read(cx);
    column()
        .id(name)
        .gap(px(5.))
        .child(header)
        .when(expanded, |s| {
            s.child(details)
                .children(package.types.iter().filter_map(|ty| {
                    let kind = ty.name;
                    let path = catalog.path(kind)?;
                    let (icon, tint) = catalog.icon(kind, t);
                    Some(
                        Item::compact(kind, icon, tint)
                            .action(muted(count(model.instances(kind).count()), t))
                            .action(Icon::ChevronRight.render(13., t.muted_foreground))
                            .render_selectable(kind, false, t)
                            .debug_selector(move || format!("open-type-{kind}"))
                            .py(px(3.))
                            .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx))),
                    )
                }))
        })
}

pub(super) fn create(
    existing: Option<Name>,
    package: &str,
    ty: &str,
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Cx,
) -> Dialog {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let mut body = column().gap_3();
    if existing.is_none() {
        body = body.child(input(
            "package-name",
            "Package name",
            package,
            |draft, v| {
                if let Draft::Create { package, .. } = draft {
                    package.clone_from(v);
                }
            },
            t,
            window,
            cx,
        ));
    }
    body = body.child(input(
        "type-name",
        if existing.is_some() {
            "Type name"
        } else {
            "First type"
        },
        ty,
        |draft, v| {
            if let Draft::Create { ty, .. } = draft {
                ty.clone_from(v);
            }
        },
        t,
        window,
        cx,
    ));
    let name = ty.trim();
    let error = if existing.is_none() && catalog.library.package(package.trim()).is_some() {
        Some("A package with this name already exists.")
    } else if catalog.types().any(|ty| ty == name)
        || catalog.documents.iter().any(|d| d.name == name)
    {
        Some("This name is already in use.")
    } else if [name, package.trim()]
        .iter()
        .any(|n| n.contains('/') || matches!(*n, "." | ".."))
    {
        Some("Enter a name without a path.")
    } else {
        None
    };
    let (title, action) = match existing {
        Some(parent) => (format!("New type in {parent}"), "Create type"),
        None => ("New local package".into(), "Create package"),
    };
    Dialog::new("new-type", title)
        .body(body.when_some(error, |s, e| s.child(Field::error_message(e, t))))
        .confirm_disabled(error.is_some() || name.is_empty() || package.trim().is_empty())
        .cancel("Cancel")
        .confirm(action)
}

#[derive(Default)]
pub(crate) struct Install {
    git: bool,
    choice: Option<usize>,
    url: String,
    path: String,
}

impl Install {
    pub(super) fn selected<'a>(&self, g: &'a WorkspaceScreen) -> Option<&'a Release> {
        let releases = &g.sidebar.catalog.library.marketplace;
        if self.git {
            releases.iter().find(|r| {
                matches!(r.package.source,Source::Git {repository,path,..}
                if repository==self.url.trim() && path==self.path.trim().trim_matches('/'))
            })
        } else {
            releases.get(self.choice?)
        }
    }

    pub(super) fn dialog(&self, g: &WorkspaceScreen, window: &mut Window, cx: &mut Cx) -> Dialog {
        let t = g.theme;
        let library = &g.sidebar.catalog.library;
        let source = Select::new("source", ["Marketplace", "Git repository"])
            .selected(usize::from(self.git))
            .on_select(cx.listener(|g, i: &usize, _, cx| {
                let library = &g.sidebar.catalog.library;
                let sample = library
                    .marketplace
                    .iter()
                    .find(|r| library.package(r.package.name).is_none())
                    .map(|r| r.package.source);
                if let Some(Draft::Install(form)) = &mut g.session_mut().type_editor.dialog {
                    form.git = *i == 1;
                    if form.url.is_empty()
                        && let Some(Source::Git {
                            repository, path, ..
                        }) = sample
                    {
                        form.url = repository.into();
                        form.path = path.into();
                    }
                    cx.notify();
                }
            }))
            .render(t, window, cx)
            .aria_label("Source")
            .w_full()
            .debug_selector(|| "package-source".into());
        let mut body = column()
            .gap_3()
            .child(Field::new("source-field", Label::new("Source"), source).render(t));
        if self.git {
            body = body
                .child(input(
                    "git-url",
                    "Repository URL",
                    &self.url,
                    |d, v| {
                        if let Draft::Install(form) = d {
                            form.url.clone_from(v);
                        }
                    },
                    t,
                    window,
                    cx,
                ))
                .child(input(
                    "git-path",
                    "Package path",
                    &self.path,
                    |d, v| {
                        if let Draft::Install(form) = d {
                            form.path.clone_from(v);
                        }
                    },
                    t,
                    window,
                    cx,
                ));
        } else {
            let select = Select::new(
                "marketplace-package",
                library.marketplace.iter().map(|r| r.package.name),
            )
            .placeholder("Choose a package")
            .selected(self.choice)
            .on_select(cx.listener(|g, i: &usize, _, cx| {
                if let Some(Draft::Install(form)) = &mut g.session_mut().type_editor.dialog {
                    form.choice = Some(*i);
                    cx.notify();
                }
            }))
            .render(t, window, cx)
            .aria_label("Package")
            .w_full()
            .debug_selector(|| "marketplace-package".into());
            body = body.child(Field::new("package-field", Label::new("Package"), select).render(t));
        }
        let release = self.selected(g);
        let installed = release.and_then(|r| library.package(r.package.name));
        let current = installed
            .zip(release)
            .is_some_and(|(p, r)| p.source == r.package.source);
        if let Some(release) = release {
            let names = release
                .package
                .types
                .iter()
                .map(|ty| ty.name)
                .collect::<Vec<_>>()
                .join(", ");
            body = body.child(muted(format!("Includes {names}"), t));
            if current {
                body = body.child(muted("This package is up to date.", t));
            }
        } else if self.git && !self.path.is_empty() && !self.url.is_empty() {
            body = body.child(Field::error_message(
                "No package found at this repository and path.",
                t,
            ));
        }
        Dialog::new("install-package", "Install package")
            .body(body)
            .cancel("Cancel")
            .confirm(if installed.is_some() {
                "Review update"
            } else {
                "Review install"
            })
            .confirm_disabled(release.is_none() || current)
    }
}
