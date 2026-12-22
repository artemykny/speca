use crate::{
    entities::Catalog,
    models::inspector::Inspector,
    views::{
        agentic_chat::{Agent, ChatClient},
        entity_view::EntityState,
        left_sidebar::BranchSidebar,
        plan_review,
        window_layout::Navigation,
    },
};
use gpui::{App, AppContext, Entity};
use std::rc::Rc;

/// Switching branches preserves each branch's open files, edits and conversations.
pub struct BranchSession {
    pub navigation: Entity<Navigation>,
    pub editor: Entity<EntityState>,
    pub inspector: Entity<Inspector>,
    pub agent: Agent,
    pub sidebar: BranchSidebar,
    pub(crate) plan: plan_review::State,
}

impl BranchSession {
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
            plan: plan_review::State::default(),
            inspector: cx.new(|_| Inspector::new(catalog)),
            agent: Agent::new(client, cx),
        }
    }
}
