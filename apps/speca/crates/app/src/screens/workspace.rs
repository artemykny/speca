mod layout;
mod refresh;

use crate::{
    session::{BranchSession, FileState},
    views::{Activity, agentic_chat::ChatClient, entity_search::Search, left_sidebar::Sidebar},
};
use components::Theme;
use gpui::{AnyElement, App, Context, FocusHandle, KeyDownEvent, Window, div, prelude::*, px};
use std::{collections::HashMap, rc::Rc};

type Panel = dyn Fn(&WorkspaceScreen, &mut Window, &mut Context<WorkspaceScreen>) -> AnyElement;

pub struct WorkspaceScreen {
    pub theme: Theme,
    pub focus: FocusHandle,
    embedded: bool,
    panel: Option<Box<Panel>>,
    client: Option<Rc<dyn ChatClient>>,
    pub(crate) refresher: Option<Box<refresh::Refresher>>,
    pub branch: usize,
    pub activity: Activity,
    pub sidebar: Sidebar,
    pub(crate) search_popup: Option<Search>,
    pub left_width: Option<f32>,
    pub right_width: Option<f32>,
    pub(crate) compact: bool,
    expanded: HashMap<String, bool>,
    sessions: HashMap<usize, BranchSession>,
}

impl WorkspaceScreen {
    pub fn new(
        sidebar: Sidebar,
        branch: usize,
        client: Option<Rc<dyn ChatClient>>,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Self {
        let sessions: HashMap<_, _> = sidebar
            .branches(cx)
            .into_iter()
            .map(|(id, tabs)| {
                (
                    id,
                    BranchSession::new(tabs, sidebar.catalog.clone(), client.clone(), cx),
                )
            })
            .collect();
        assert!(sessions.contains_key(&branch), "Missing selected branch");
        Self {
            theme,
            focus: cx.focus_handle(),
            embedded: false,
            panel: None,
            client,
            refresher: None,
            branch,
            activity: Activity::Workspace,
            sidebar,
            search_popup: None,
            left_width: None,
            right_width: None,
            compact: false,
            expanded: HashMap::new(),
            sessions,
        }
    }

    /// Let a parent view handle the window theme and keyboard focus.
    pub fn embedded(mut self) -> Self {
        self.embedded = true;
        self
    }

    pub fn set_content(
        &mut self,
        render: impl Fn(&Self, &mut Window, &mut Context<Self>) -> AnyElement + 'static,
    ) {
        self.panel = Some(Box::new(render));
    }

    pub fn clear_content(&mut self) {
        self.panel = None;
    }

    pub fn bind_window(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        cx.on_focus_lost(window, |app, window, cx| {
            window.focus(&app.focus, cx);
        })
        .detach();
    }

    pub(crate) fn standalone(&self) -> bool {
        self.panel.is_some()
    }

    pub fn session(&self) -> &BranchSession {
        self.session_for(self.branch)
    }

    pub fn can_edit(&self, entity: &'static str, cx: &App) -> bool {
        let branch = &self.sidebar.branches.read(cx).local[&self.branch];
        let catalog = &self.sidebar.catalog;
        branch.active
            && catalog.document(entity).external_source.is_none()
            && !catalog.sdk_definition(entity)
    }

    pub(crate) fn save_file(&mut self, path: &'static str, cx: &mut Context<Self>) {
        let name = self.sidebar.catalog.key(path);
        let session = self.session();
        if self.can_edit(name, cx) && session.file_state(path, cx) == FileState::Unsaved {
            session.inspector.update(cx, |model, _| model.save(name));
            self.resume_approvals(name, cx);
            cx.notify();
        }
    }

    pub fn session_mut(&mut self) -> &mut BranchSession {
        self.session_for_mut(self.branch)
    }

    pub fn session_for(&self, branch: usize) -> &BranchSession {
        &self.sessions[&branch]
    }

    pub fn session_for_mut(&mut self, branch: usize) -> &mut BranchSession {
        self.sessions.get_mut(&branch).expect("known branch")
    }

    pub(crate) fn add_branch(&mut self, branch: usize, cx: &mut App) {
        let catalog = self.session().inspector.read(cx).original_catalog().clone();
        self.sessions.insert(
            branch,
            BranchSession::new(&[], catalog, self.client.clone(), cx),
        );
    }

    pub(crate) fn remove_branch(&mut self, branch: usize) {
        self.sessions.remove(&branch);
    }

    pub(crate) fn expanded(&self, label: &str, initial: bool) -> bool {
        self.expanded.get(label).copied().unwrap_or(initial)
    }

    pub fn set_expanded(&mut self, label: &str, open: bool) {
        self.expanded.insert(label.to_owned(), open);
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        match key.key.as_str() {
            "tab" if key.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            "escape" => window.focus(&self.focus, cx),
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
        cx.notify();
    }
}

impl Render for WorkspaceScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sidebar.catalog = self.session().inspector.read(cx).catalog().clone();
        if !self.embedded {
            self.theme = Theme::from_appearance(window.appearance());
        }
        // Keep window-local inputs and popovers separate when switching branches.
        let id = ("branch", self.branch);
        let body = window.with_element_namespace(id, |window| match &self.panel {
            Some(panel) => panel(self, window, cx),
            None => layout::render(self, cx),
        });
        div()
            .id(id)
            .debug_selector(|| "speca".into())
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(|g, event: &KeyDownEvent, window, cx| {
                if g.session().type_editor.dialog.is_some() {
                    return;
                }
                if g.search_shortcut(event, window, cx) || g.search_popup.is_some() {
                    return;
                }
                let key = &event.keystroke;
                let command = if cfg!(target_os = "macos") {
                    key.modifiers.platform
                } else {
                    key.modifiers.control
                };
                if command
                    && key.key == "s"
                    && !key.modifiers.shift
                    && !key.modifiers.alt
                    && let Some(path) = g.session().navigation.read(cx).current_file()
                {
                    window.prevent_default();
                    cx.stop_propagation();
                    g.save_file(path, cx);
                }
            }))
            .when(!self.embedded, |root| {
                root.on_key_down(cx.listener(Self::key_down))
            })
            .size_full()
            .overflow_hidden()
            .font_family(components::FONT_FAMILY)
            .bg(self.theme.background)
            .text_color(self.theme.foreground)
            .text_size(px(14.))
            .line_height(px(20.))
            .child(body)
            .children(crate::views::child_actions::dialog(self, window, cx))
            .children(crate::views::entity_types::dialog(self, window, cx))
    }
}
