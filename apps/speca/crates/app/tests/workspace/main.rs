//! Exercise workspace behavior with a local test project and in-memory services.

mod project;

// GPUI only exposes the element selectors used by the workspace tests in debug builds.
#[cfg(debug_assertions)]
mod chat;
#[cfg(debug_assertions)]
mod refresh;
#[cfg(debug_assertions)]
mod setup;
#[cfg(debug_assertions)]
mod sidebar;
#[cfg(debug_assertions)]
mod tests;
