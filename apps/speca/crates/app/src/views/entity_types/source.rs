use super::{Cx, Draft, Handler, Name, column, input_field, muted};
use crate::{
    WorkspaceScreen,
    models::inspector::types::{Release, Source},
};
use components::{Dialog, Field, Input, Label, Select, Theme};
use gpui::{App, SharedString, Window, prelude::*};
use std::rc::Rc;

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
            let url = self.url.trim();
            let package_path = self.path.trim().trim_matches('/');
            releases.iter().find(|r| {
                matches!(r.package.source, Source::Git { repository, path, .. }
                    if repository == url && path == package_path)
            })
        } else {
            releases.get(self.choice?)
        }
    }

    pub(super) fn dialog(&self, g: &WorkspaceScreen, window: &mut Window, cx: &mut Cx) -> Dialog {
        let library = &g.sidebar.catalog.library;
        let source = if self.git {
            PackageSource::Git {
                repository: self.url.clone().into(),
                path: self.path.clone().into(),
            }
        } else {
            PackageSource::Marketplace {
                packages: library.marketplace.iter().map(|r| r.package.name).collect(),
                selected: self.choice,
            }
        };
        let offer = if let Some(release) = self.selected(g) {
            let package = &release.package;
            let types = package.types.iter().map(|ty| ty.name).collect();
            match library.package(package.name) {
                Some(installed) if installed.source == package.source => {
                    PackageOffer::Current(types)
                }
                Some(_) => PackageOffer::Update(types),
                None => PackageOffer::Install(types),
            }
        } else if self.git && !self.path.is_empty() && !self.url.is_empty() {
            PackageOffer::Missing
        } else {
            PackageOffer::Empty
        };
        let on_action = cx.listener(|g, action: &Action, _, cx| action.apply(g, cx));
        source.dialog_with(offer, g.theme, window, cx, Some(Rc::new(on_action)))
    }
}

enum Action {
    Source(usize),
    Package(usize),
    Repository(String),
    Path(String),
}

impl Action {
    fn apply(&self, g: &mut WorkspaceScreen, cx: &mut Cx) {
        let library = g.sidebar.catalog.library.clone();
        let Some(Draft::Install(form)) = &mut g.session_mut().type_editor.dialog else {
            return;
        };
        match self {
            Self::Source(index) => {
                form.git = *index == 1;
                if form.url.is_empty()
                    && let Some(Source::Git {
                        repository, path, ..
                    }) = library
                        .marketplace
                        .iter()
                        .find(|r| library.package(r.package.name).is_none())
                        .map(|r| r.package.source)
                {
                    form.url = repository.into();
                    form.path = path.into();
                }
            }
            Self::Package(index) => form.choice = Some(*index),
            Self::Repository(url) => form.url.clone_from(url),
            Self::Path(path) => form.path.clone_from(path),
        }
        cx.notify();
    }
}

pub enum PackageSource {
    Marketplace {
        packages: Vec<Name>,
        selected: Option<usize>,
    },
    Git {
        repository: SharedString,
        path: SharedString,
    },
}

pub enum PackageOffer {
    Empty,
    Missing,
    Install(Vec<Name>),
    Update(Vec<Name>),
    Current(Vec<Name>),
}

impl PackageSource {
    pub fn dialog(
        self,
        offer: PackageOffer,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Dialog {
        self.dialog_with(offer, t, window, cx, None)
    }

    fn dialog_with(
        self,
        offer: PackageOffer,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
        on_action: Option<Handler<Action>>,
    ) -> Dialog {
        let mut source = Select::new("source", ["Marketplace", "Git repository"])
            .selected(usize::from(matches!(self, Self::Git { .. })));
        if let Some(handler) = on_action.clone() {
            source =
                source.on_select(move |i, window, cx| handler(&Action::Source(*i), window, cx));
        }
        let source = source
            .render(t, window, cx)
            .aria_label("Source")
            .w_full()
            .debug_selector(|| "package-source".into());
        let mut body = column()
            .gap_3()
            .child(Field::new("source-field", Label::new("Source"), source).render(t));
        match self {
            Self::Git { repository, path } => {
                let mut url = Input::new("git-url", repository);
                let mut path = Input::new("git-path", path);
                if let Some(handler) = on_action {
                    let edit_url = handler.clone();
                    url = url.on_change(move |v, window, cx| {
                        edit_url(&Action::Repository(v.clone()), window, cx)
                    });
                    path = path.on_change(move |v, window, cx| {
                        handler(&Action::Path(v.clone()), window, cx)
                    });
                }
                body = body
                    .child(input_field("git-url", "Repository URL", url, t, window, cx))
                    .child(input_field("git-path", "Package path", path, t, window, cx));
            }
            Self::Marketplace { packages, selected } => {
                let mut select = Select::new("marketplace-package", packages)
                    .placeholder("Choose a package")
                    .selected(selected);
                if let Some(handler) = on_action {
                    select = select
                        .on_select(move |i, window, cx| handler(&Action::Package(*i), window, cx));
                }
                let select = select
                    .render(t, window, cx)
                    .aria_label("Package")
                    .w_full()
                    .debug_selector(|| "marketplace-package".into());
                body = body
                    .child(Field::new("package-field", Label::new("Package"), select).render(t));
            }
        }
        match &offer {
            PackageOffer::Install(types)
            | PackageOffer::Update(types)
            | PackageOffer::Current(types) => {
                body = body.child(muted(format!("Includes {}", types.join(", ")), t));
                if matches!(offer, PackageOffer::Current(_)) {
                    body = body.child(muted("This package is up to date.", t));
                }
            }
            PackageOffer::Missing => {
                body = body.child(
                    Field::error_message("No package found at this repository and path.", t)
                        .debug_selector(|| "package-not-found".into()),
                );
            }
            PackageOffer::Empty => {}
        }
        Dialog::new("install-package", "Install package")
            .body(body)
            .cancel("Cancel")
            .confirm(
                if matches!(offer, PackageOffer::Update(_) | PackageOffer::Current(_)) {
                    "Review update"
                } else {
                    "Review install"
                },
            )
            .confirm_disabled(!matches!(
                offer,
                PackageOffer::Install(_) | PackageOffer::Update(_)
            ))
    }
}
