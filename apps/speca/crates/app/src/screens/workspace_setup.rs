mod connection;
mod marketplace;
mod preview;
mod review;
#[cfg(all(test, debug_assertions))]
mod tests;

pub use connection::{ConnectionError, MarketplaceConnection};
pub use marketplace::{MarketplaceRow, RootTypePicker};
pub use preview::{InstallError, RootTypeDetails};
pub use review::{Branch, FolderReview};

use crate::models::fields::{ChildField, Field};
use components::{Button, ButtonVariant, Card, Dialog, Empty, Icon, Theme, control_focus};
use gpui::{
    AnyElement, App, Context, Div, FocusHandle, KeyDownEvent, Pixels, ScrollHandle, Size, Stateful,
    Window, div, prelude::*, px, size,
};
use std::{collections::HashSet, rc::Rc};

pub enum Repository {
    Folder { has_files: bool },
    Git { branch: &'static str },
}

pub struct RootType {
    pub name: &'static str,
    pub fields: Vec<Field>,
    pub children: Vec<ChildField>,
}

pub struct Package {
    pub name: &'static str,
    pub types: Vec<RootType>,
}

pub struct Marketplace {
    pub name: String,
    pub packages: Vec<Package>,
}

pub type InstallPackage = dyn FnMut(&Marketplace, &Package) -> Result<(), &'static str>;

pub struct SetupOptions {
    pub folder: &'static str,
    pub repository: Repository,
    pub check_brief: Box<dyn Fn(&str) -> bool>,
    pub install_package: Box<InstallPackage>,
    pub marketplaces: Vec<Marketplace>,
    pub connect: fn(&str) -> Vec<Package>,
    pub marketplace_url: &'static str,
    pub marketplace_name: &'static str,
}

#[derive(Clone, Copy)]
enum Page {
    Review,
    Marketplace,
    Details(TypeId),
    Connect,
    Cancelled,
    Success,
}

enum SetupEvent {
    Show(Page),
    EditBranch,
    BranchChanged(String),
    SubmitBranch { restore_focus: bool },
    Initialize,
    Finish,
    OpenPicker,
    ChooseLocal,
    Search(String),
    SearchKey(KeyDownEvent),
    SubmitSearch,
    Activate(usize),
    Preview(usize),
    UseType,
    ConnectionChanged(usize, String),
    Connect,
}

type Listener = dyn Fn(&SetupEvent, &mut Window, &mut App);

/// The setup forms and dialogs share styling and an optional event listener.
pub struct SetupView {
    theme: Theme,
    listener: Option<Rc<Listener>>,
    focus_next: Option<&'static str>,
}

pub struct SetupFinished;

impl gpui::EventEmitter<SetupFinished> for WorkspaceSetup {}

#[derive(Clone, Copy, PartialEq, Eq)]
struct TypeId {
    market: usize,
    package: usize,
    kind: usize,
}

pub struct WorkspaceSetup {
    pub theme: Theme,
    folder: &'static str,
    repository: Repository,
    branch: String,
    editing: Option<String>,
    brief_exists: bool,
    check_brief: Box<dyn Fn(&str) -> bool>,
    page: Page,
    selected: Option<TypeId>,
    type_list: ScrollHandle,
    field_list: ScrollHandle,
    highlighted: Option<TypeId>,
    collapsed_markets: HashSet<usize>,
    expanded_packages: HashSet<(usize, usize)>,
    error: Option<(TypeId, &'static str)>,
    marketplaces: Vec<Marketplace>,
    connect: fn(&str) -> Vec<Package>,
    connection: [String; 2],
    install_package: Box<InstallPackage>,
    query: String,
    focus_next: Option<&'static str>,
}

fn row() -> Div {
    div().flex().items_center().gap_2()
}

fn column() -> Div {
    div().flex().flex_col().min_w_0()
}

fn footer() -> Div {
    row().w_full().flex_wrap().justify_end()
}

impl WorkspaceSetup {
    pub fn new(options: SetupOptions, theme: Theme) -> Self {
        let branch = match options.repository {
            Repository::Folder { .. } => "main",
            Repository::Git { branch, .. } => branch,
        };
        Self {
            theme,
            folder: options.folder,
            repository: options.repository,
            branch: branch.into(),
            editing: None,
            brief_exists: (options.check_brief)(options.folder),
            check_brief: options.check_brief,
            page: Page::Review,
            selected: None,
            type_list: ScrollHandle::new(),
            field_list: ScrollHandle::new(),
            highlighted: None,
            error: None,
            marketplaces: options.marketplaces,
            collapsed_markets: HashSet::new(),
            expanded_packages: HashSet::new(),
            connect: options.connect,
            connection: [
                options.marketplace_url.into(),
                options.marketplace_name.into(),
            ],
            install_package: options.install_package,
            query: String::new(),
            focus_next: None,
        }
    }

    fn root_type(&self, id: TypeId) -> &RootType {
        &self.marketplaces[id.market].packages[id.package].types[id.kind]
    }

    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        if matches!(page, Page::Cancelled) {
            self.selected = None;
            self.editing = None;
            if matches!(self.repository, Repository::Folder { .. }) {
                self.branch = "main".into();
            }
        }
        self.page = page;
        self.focus_next = Some(match page {
            Page::Review => "root-type",
            Page::Marketplace => "type-search",
            Page::Details(_) => {
                self.field_list.scroll_to_item(0);
                "type-fields"
            }
            Page::Connect => "market-url",
            Page::Success => "finish-setup",
            Page::Cancelled => "page",
        });
        cx.notify();
    }

    fn handle(&mut self, event: &SetupEvent, window: &mut Window, cx: &mut Context<Self>) {
        match *event {
            SetupEvent::Show(page) => self.show(page, cx),
            SetupEvent::EditBranch => {
                self.editing = Some(self.branch.clone());
                self.focus_next = Some("initial-branch-name");
                cx.notify();
            }
            SetupEvent::BranchChanged(ref value) => {
                if let Some(edit) = &mut self.editing {
                    edit.clone_from(value);
                    cx.notify();
                }
            }
            SetupEvent::SubmitBranch { restore_focus } => {
                self.submit_branch(cx);
                if restore_focus && self.editing.is_none() {
                    self.focus_next = Some("edit-branch");
                }
            }
            SetupEvent::Initialize => self.initialize(cx),
            SetupEvent::Finish => cx.emit(SetupFinished),
            SetupEvent::OpenPicker => self.open_picker(cx),
            SetupEvent::ChooseLocal => {
                self.selected = None;
                self.show(Page::Review, cx);
            }
            SetupEvent::Search(ref query) => self.filter(query, cx),
            SetupEvent::SearchKey(ref key) => self.search_key(key, window, cx),
            SetupEvent::SubmitSearch => self.submit_search(cx),
            SetupEvent::Activate(index) => self.select_row(index, cx),
            SetupEvent::Preview(index) => self.preview_row(index, cx),
            SetupEvent::UseType => self.use_type(cx),
            SetupEvent::ConnectionChanged(index, ref value) => {
                self.connection[index].clone_from(value);
                cx.notify();
            }
            SetupEvent::Connect => self.connect_marketplace(cx),
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key != "escape" {
            return;
        }
        match self.page {
            Page::Review if self.editing.is_some() => {
                self.editing = None;
                self.focus_next = Some("edit-branch");
            }
            Page::Connect => self.show(Page::Marketplace, cx),
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
        cx.notify();
    }

    fn screen(
        &mut self,
        bounds: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let view = SetupView {
            theme: t,
            listener: Some(Rc::new(cx.listener(Self::handle))),
            focus_next: self.focus_next.take(),
        };
        let content = match self.page {
            Page::Review | Page::Marketplace | Page::Details(_) => self.review(&view, window, cx),
            Page::Connect => view.connection(
                MarketplaceConnection {
                    url: &self.connection[0],
                    name: &self.connection[1],
                    error: self.connection_error(),
                },
                window,
                cx,
            ),
            Page::Cancelled => Empty::new("Setup canceled")
                .description(format!("No files changed in {}.", self.folder))
                .content(view.navigate("return-to-setup", "Return to setup", Page::Review))
                .render(t),
            Page::Success => view.success(window, cx),
        };
        let page = view.focus("page", window, cx).tab_stop(false);
        let popup = match self.page {
            Page::Marketplace => Some(self.marketplace(&view, bounds, window, cx)),
            Page::Details(id) => {
                let market = &self.marketplaces[id.market];
                let package = &market.packages[id.package];
                Some(
                    view.root_type_details(
                        RootTypeDetails {
                            marketplace: &market.name,
                            package: package.name,
                            root_type: self.root_type(id),
                            selected: self.selected == Some(id),
                            error: self
                                .error
                                .filter(|(failed, _)| *failed == id)
                                .map(|(_, reason)| reason),
                        },
                        &self.field_list,
                        bounds,
                        window,
                        cx,
                    ),
                )
            }
            _ => None,
        };
        view.screen(content, popup)
            .track_focus(&page)
            .on_key_down(cx.listener(Self::key_down))
    }
}

impl SetupView {
    pub fn new(theme: Theme) -> Self {
        Self {
            theme,
            listener: None,
            focus_next: None,
        }
    }

    fn on<E, F: Fn(&E) -> SetupEvent + 'static>(
        &self,
        event: F,
    ) -> impl Fn(&E, &mut Window, &mut App) + use<E, F> {
        let listener = self.listener.clone();
        move |value, window, cx| {
            if let Some(listener) = &listener {
                listener(&event(value), window, cx);
            }
        }
    }

    fn navigate(&self, id: &'static str, label: &'static str, target: Page) -> Stateful<Div> {
        Button::new(id, label)
            .variant(ButtonVariant::Outline)
            .on_click(self.on(move |_| SetupEvent::Show(target)))
            .render(self.theme)
            .debug_selector(move || id.into())
    }

    fn focus(&self, id: &'static str, window: &mut Window, cx: &mut App) -> FocusHandle {
        let handle = control_focus(format!("setup-focus-{id}"), window, cx);
        if self.focus_next == Some(id) {
            let focus = handle.clone();
            window.on_next_frame(move |w, cx| {
                if focus.is_rendered(w) {
                    focus.focus(w, cx);
                }
            });
        }
        handle
    }

    fn popup(
        &self,
        dialog: Dialog,
        bounds: Size<Pixels>,
        width: f32,
        height: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let extent = size(
            (bounds.width - px(32.)).clamp(px(0.), px(width)),
            (bounds.height - px(32.)).clamp(px(0.), px(height)),
        );
        let dialog = if self.listener.is_some() {
            dialog
        } else {
            dialog.inline()
        };
        dialog.render_popup(extent, self.theme, window, cx)
    }

    pub fn success(&self, window: &mut Window, cx: &mut App) -> Div {
        let t = self.theme;
        let focus = self.focus("finish-setup", window, cx);
        let finish = Button::new("finish-setup", "Finish setup")
            .on_click(self.on(|_| SetupEvent::Finish))
            .render(t)
            .track_focus(&focus)
            .debug_selector(|| "finish-setup".into());
        Card::new()
            .content(
                Empty::new("Workspace initialized")
                    .icon(Icon::CheckCircle)
                    .content(finish)
                    .render(t)
                    .id("setup-opened")
                    .role(gpui::Role::Status)
                    .aria_label("Workspace initialized")
                    .debug_selector(|| "setup-opened".into()),
            )
            .render(t)
    }

    pub fn screen(&self, content: Div, popup: Option<AnyElement>) -> Stateful<Div> {
        div()
            .id("workspace-setup")
            .debug_selector(|| "workspace-setup".into())
            .relative()
            .size_full()
            .bg(self.theme.background)
            .child(self.card(content))
            .children(popup)
    }

    pub fn card(&self, content: Div) -> Stateful<Div> {
        div()
            .id("setup-viewport")
            .size_full()
            .overflow_y_scroll()
            .child(
                column()
                    .min_h_full()
                    .items_center()
                    .justify_center()
                    .p_4()
                    .child(content.w_full().max_w(px(448.)).flex_none()),
            )
    }
}

impl Render for WorkspaceSetup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let setup = cx.entity();
        gpui::container_query(move |bounds, window, cx| {
            setup.update(cx, |s, cx| s.screen(bounds, window, cx))
        })
    }
}
