mod chat;
mod examples;
mod files;
pub mod previews;
mod project;
mod refresh;
mod sidebar;
mod window_layout;

pub use app::{entities::kind_icon, views::Activity};
pub use chat::{EFFORTS, MODELS};
pub use examples::{
    AGENTIC_CHAT, ENTITIES, Example, ExampleState, RIGHT_SIDEBAR, WINDOW_LAYOUT, WORKSPACE,
    WORKSPACE_SETUP, file_names,
};

#[cfg(all(test, debug_assertions))]
mod tests;
