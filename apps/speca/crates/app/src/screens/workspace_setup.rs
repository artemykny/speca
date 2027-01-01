mod connection;
mod marketplace;
mod preview;
mod review;

use crate::models::fields::{ChildField, Field};
use components::{Button, ButtonVariant, Card, Empty, Icon, Theme, control_focus};
use gpui::{
    Context, Div, FocusHandle, KeyDownEvent, Pixels, ScrollHandle, Size, Stateful, Window, div,
    prelude::*, px, size,
};
use std::collections::HashSet;

pub enum Repository {
    Folder { has_files: bool },
    Git { branch: &'static str },
}

pub enum BriefStatus {
    Missing,
    Present,
    AppearsOnInitialize,
}

pub enum Child {
    Named(ChildField),
    Collection(ChildField),
}

pub struct RootType {
    pub name: &'static str,
    pub fields: Vec<Field>,
    pub children: Vec<Child>,
}

pub struct Package {
    pub name: &'static str,
    pub types: Vec<RootType>,
}

pub struct Marketplace {
    pub name: String,
    pub packages: Vec<Package>,
}

pub struct SetupOptions {
    pub folder: &'static str,
    pub repository: Repository,
    pub brief: BriefStatus,
    pub install_failure: Option<&'static str>,
    pub marketplaces: Vec<Marketplace>,
    pub connect: fn(&str) -> Vec<Package>,
    pub example_url: &'static str,
    pub example_name: &'static str,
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
    brief: BriefStatus,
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
    install_failure: Option<&'static str>,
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
            brief: options.brief,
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
            connection: [options.example_url.into(), options.example_name.into()],
            install_failure: options.install_failure,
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

    fn navigate(
        &self,
        id: &'static str,
        label: &'static str,
        target: Page,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        Button::new(id, label)
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(move |s, _, _, cx| s.show(target, cx)))
            .render(self.theme)
            .debug_selector(move || id.into())
    }

    fn focus(&self, id: &'static str, window: &mut Window, cx: &mut Context<Self>) -> FocusHandle {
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
        let content = match self.page {
            Page::Review | Page::Marketplace | Page::Details(_) => self.review(window, cx),
            Page::Connect => self.connection(window, cx),
            Page::Cancelled => Empty::new("Setup canceled")
                .description(format!("No files changed in {}.", self.folder))
                .content(self.navigate("return-to-setup", "Return to setup", Page::Review, cx))
                .render(t),
            Page::Success => {
                let focus = self.focus("finish-setup", window, cx);
                let finish = Button::new("finish-setup", "Finish setup")
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(SetupFinished)))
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
        };
        let page = self.focus("page", window, cx).tab_stop(false);
        let extent = |width, height| {
            size(
                (bounds.width - px(32.)).clamp(px(0.), px(width)),
                (bounds.height - px(32.)).clamp(px(0.), px(height)),
            )
        };
        let popup = match self.page {
            Page::Marketplace => Some(self.marketplace(extent(448., 492.), window, cx)),
            Page::Details(id) => {
                let kind = self.root_type(id);
                let rows = kind.fields.len() + kind.children.len().max(1);
                let height = (248. + rows as f32 * 27.).min(600.);
                Some(self.type_details(id, extent(480., height), window, cx))
            }
            _ => None,
        };
        self.focus_next = None;
        div()
            .id("workspace-setup")
            .track_focus(&page)
            .relative()
            .size_full()
            .on_key_down(cx.listener(Self::key_down))
            .bg(t.background)
            .child(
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
                    ),
            )
            .children(popup)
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
