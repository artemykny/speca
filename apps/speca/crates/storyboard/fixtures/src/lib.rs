mod chat;
mod examples;
mod files;
mod plans;
pub mod previews;
mod project;
mod sidebar;
mod window_layout;

pub use app::{entities::kind_icon, views::Activity};
pub use chat::{EFFORTS, MODELS};
pub use examples::{
    AGENTIC_CHAT, ENTITIES, Example, ExampleState, PLAN_REVIEW, RIGHT_SIDEBAR, WINDOW_LAYOUT,
    WORKSPACE, file_names,
};

#[cfg(all(test, debug_assertions))]
mod tests;
