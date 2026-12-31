use crate::{
    entities::Catalog,
    models::inspector::Inspector,
    views::{
        agentic_chat::{Agent, ChatClient},
        entity_view::EntityState,
        left_sidebar::BranchSidebar,
        window_layout::Navigation,
    },
};
use gpui::{App, AppContext, Entity};
use std::rc::Rc;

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
    pub agent: Agent,
    pub sidebar: BranchSidebar,
}

impl BranchSession {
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
            agent: Agent::new(client, cx),
        }
    }
}
