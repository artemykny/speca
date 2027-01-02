use super::{
    Cx, Draft, Handler, Name, action, column, count, heading, input, muted, notice, open_file, row,
    show, source::Install, trigger,
};
use crate::{WorkspaceScreen, models::inspector::types::Source};
use components::{ButtonVariant, Collapsible, Dialog, Field, Icon, Item, Theme};
use gpui::{Div, FontWeight, Hsla, Stateful, Window, prelude::*, px};
use std::rc::Rc;

enum Action {
    Create(Option<Name>),
    Install,
    Toggle(Name, bool),
    Review(Name),
    Open(Name),
}

impl Action {
    fn apply(&self, g: &mut WorkspaceScreen, cx: &mut Cx) {
        match *self {
            Self::Create(existing) => show(
                g,
                Draft::Create {
                    existing,
                    package: existing.unwrap_or_default().into(),
                    ty: String::new(),
                },
                cx,
            ),
            Self::Install => show(g, Draft::Install(Install::default()), cx),
            Self::Toggle(name, open) => {
                g.set_expanded(&format!("package-{name}"), open);
                cx.notify();
            }
            Self::Review(name) => g.review_package(name, cx),
            Self::Open(kind) => {
                if let Some(path) = g.sidebar.catalog.path(kind) {
                    open_file(g, path, cx);
                }
            }
        }
    }
}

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
    let model = g.session().inspector.read(cx);
    let groups = library
        .packages
        .iter()
        .map(|package| {
            let name = package.name;
            let expanded = g.expanded(&format!("package-{name}"), package.source != Source::Plugin);
            let status = library.remote(name).map(|release| {
                if release.package.source == package.source {
                    PackageStatus::Current
                } else {
                    PackageStatus::UpdateAvailable
                }
            });
            let types = package
                .types
                .iter()
                .filter(|_| expanded)
                .filter_map(|ty| {
                    let kind = ty.name;
                    catalog.path(kind)?;
                    Some(PackageType {
                        name: kind,
                        icon: catalog.icon(kind, t),
                        usage: model.instances(kind).count(),
                    })
                })
                .collect();
            PackageGroup {
                name,
                source: package.source,
                status,
                dependencies: library.dependencies(package),
                expanded,
                types,
            }
        })
        .collect();
    PackageList { editable, groups }.render_with(
        t,
        notice(library.root, g, cx),
        Some(Rc::new(
            cx.listener(|g, action: &Action, _, cx| action.apply(g, cx)),
        )),
    )
}

pub struct PackageList {
    pub editable: bool,
    pub groups: Vec<PackageGroup>,
}

pub struct PackageGroup {
    pub name: Name,
    pub source: Source,
    pub status: Option<PackageStatus>,
    pub dependencies: Vec<Name>,
    pub expanded: bool,
    pub types: Vec<PackageType>,
}

pub enum PackageStatus {
    Current,
    UpdateAvailable,
}

pub struct PackageType {
    pub name: Name,
    pub icon: (Icon, Hsla),
    pub usage: usize,
}

impl PackageList {
    pub fn render(self, t: Theme) -> Div {
        self.render_with(t, None, None)
    }

    fn render_with(self, t: Theme, notice: Option<Div>, on_action: Option<Handler<Action>>) -> Div {
        let header =
            row()
                .flex_wrap()
                .child(heading("Packages").mr_auto())
                .when(self.editable, |s| {
                    s.child(
                        action("create-package", "New package", Icon::Plus)
                            .variant(ButtonVariant::Outline)
                            .on_click(trigger(&on_action, Action::Create(None)))
                            .render(t)
                            .debug_selector(|| "create-package".into()),
                    )
                    .child(
                        action("install-package", "Install", Icon::DownloadSimple)
                            .variant(ButtonVariant::Default)
                            .on_click(trigger(&on_action, Action::Install))
                            .render(t)
                            .debug_selector(|| "install-package".into()),
                    )
                });
        column()
            .gap(px(16.))
            .child(header)
            .children(notice)
            .children(
                self.groups
                    .into_iter()
                    .map(|group| group.render(self.editable, t, &on_action)),
            )
    }
}

impl PackageGroup {
    fn render(
        self,
        editable: bool,
        t: Theme,
        on_action: &Option<Handler<Action>>,
    ) -> Stateful<Div> {
        let name = self.name;
        let toggle = Collapsible::new(name, name, self.expanded)
            .on_change(trigger(on_action, Action::Toggle(name, !self.expanded)))
            .render_compact_trigger(t)
            .px_0()
            .font_weight(FontWeight::SEMIBOLD)
            .debug_selector(move || format!("package-{name}"));
        let header = row()
            .flex_wrap()
            .pb_1()
            .border_b_1()
            .border_color(t.border)
            .child(toggle)
            .child(muted(self.source.origin(), t).mr_auto());
        let header = match (self.source, self.status) {
            (Source::Local, _) if editable => header.child(
                action("new-type", "New type", Icon::Plus)
                    .aria_label(format!("Add type to {name}"))
                    .on_click(trigger(on_action, Action::Create(Some(name))))
                    .render(t)
                    .debug_selector(move || format!("new-type-{name}")),
            ),
            (Source::Git { .. }, Some(PackageStatus::Current)) => {
                header.child(muted("Up to date", t))
            }
            (Source::Git { .. }, Some(PackageStatus::UpdateAvailable)) if editable => header.child(
                action("review-update", "Review update", Icon::ArrowClockwise)
                    .variant(ButtonVariant::Outline)
                    .on_click(trigger(on_action, Action::Review(name)))
                    .render(t)
                    .debug_selector(move || format!("update-{name}")),
            ),
            _ => header,
        };
        let mut details = column().gap_1();
        if let Source::Git {
            repository,
            path,
            revision,
        } = self.source
        {
            details = details.child(muted(format!("{repository} / {path}  @{revision}"), t));
        }
        let details = details.when(!self.dependencies.is_empty(), |s| {
            s.child(muted(format!("Uses {}", self.dependencies.join(", ")), t))
        });
        column()
            .id(name)
            .gap(px(5.))
            .child(header)
            .when(self.expanded, |s| {
                s.child(details).children(self.types.into_iter().map(|ty| {
                    let kind = ty.name;
                    let (icon, tint) = ty.icon;
                    Item::compact(kind, icon, tint)
                        .action(muted(count(ty.usage), t))
                        .action(Icon::ChevronRight.render(13., t.muted_foreground))
                        .render_selectable(kind, false, t)
                        .debug_selector(move || format!("open-type-{kind}"))
                        .py(px(3.))
                        .on_click(trigger(on_action, Action::Open(kind)))
                }))
            })
    }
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
