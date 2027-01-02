pub mod agentic_chat;
pub mod entity_search;
pub mod entity_types;
pub mod entity_view;
pub mod foundations;
pub mod left_sidebar;
mod placeholder;
pub mod prompt;
pub mod review;
pub mod right_sidebar;
pub mod source;
pub mod window_layout;
pub mod workspace;
pub mod workspace_setup;

pub use placeholder::placeholder;

pub trait Host: storyboard::Host {
    fn theme(&self) -> components::Theme {
        crate::design::theme(self.palette().dark)
    }
}

impl Host for crate::Gallery {}
