use crate::{
    entities::Catalog,
    models::inspector::{Inspector, propagation::Plan, refresh::Phase},
    views::{
        agentic_chat::{Agent, ChatClient},
        entity_view::{EntityState, ReviewMode},
        left_sidebar::BranchSidebar,
        window_layout::Navigation,
    },
};
use gpui::{App, AppContext, Entity, Task};
use std::{collections::HashMap, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileState {
    Saved,
    Unsaved,
    Incomplete,
}

impl FileState {
    pub(crate) fn unsaved(self) -> bool {
        self != Self::Saved
    }
}

/// Switching branches preserves each branch's open files, edits and conversations.
pub struct BranchSession {
    pub navigation: Entity<Navigation>,
    pub editor: Entity<EntityState>,
    pub inspector: Entity<Inspector>,
    pub(crate) type_editor: crate::views::entity_types::State,
    pub(crate) child_action: Option<crate::views::child_actions::Draft>,
    pub(crate) propagation_mode: ReviewMode,
    pub(crate) refresh_tasks: HashMap<&'static str, Task<()>>,
    pub agent: Agent,
    pub sidebar: BranchSidebar,
}

impl BranchSession {
    pub(crate) fn propagation_plan(&self, cx: &App) -> Plan {
        let model = self.inspector.read(cx);
        let editor = self.editor.read(cx);
        let catalog = model.catalog();
        model.propagation_plan(|name| editor.file_incomplete(catalog, catalog.file_key(name)))
    }

    pub(crate) fn review_file(&self, path: &'static str, cx: &App) -> (&'static str, FileState) {
        let model = self.inspector.read(cx);
        let file = (path, self.file_state(path, cx));
        if file.1.unsaved() {
            return file;
        }
        model
            .refreshes
            .get(model.catalog().key(path))
            .filter(|r| matches!(r.phase, Phase::Review | Phase::Conflict))
            .into_iter()
            .flat_map(|r| {
                r.report.edited_files().filter(|&file| {
                    r.phase == Phase::Review
                        || r.conflicts
                            .iter()
                            .any(|c| c.file == file && c.resolution.is_none())
                })
            })
            .map(|path| (path, self.file_state(path, cx)))
            .find(|(_, state)| state.unsaved())
            .unwrap_or(file)
    }

    pub(crate) fn file_state(&self, path: &'static str, cx: &App) -> FileState {
        let model = self.inspector.read(cx);
        let catalog = model.catalog();
        let file = catalog.file_key(catalog.key(path));
        if self.editor.read(cx).file_incomplete(catalog, file) {
            FileState::Incomplete
        } else if model.unsaved(file) {
            FileState::Unsaved
        } else {
            FileState::Saved
        }
    }

    pub(crate) fn new(
        tabs: &[&'static str],
        catalog: Catalog,
        client: Option<Rc<dyn ChatClient>>,
        cx: &mut App,
    ) -> Self {
        Self {
            navigation: cx.new(|_| Navigation::new(tabs)),
            editor: cx.new(|_| EntityState::default()),
            sidebar: BranchSidebar::new(&catalog, cx),
            inspector: cx.new(|_| Inspector::new(catalog)),
            type_editor: Default::default(),
            child_action: None,
            propagation_mode: ReviewMode::default(),
            refresh_tasks: HashMap::new(),
            agent: Agent::new(client, cx),
        }
    }
}
