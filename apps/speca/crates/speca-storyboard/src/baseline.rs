//! Compile the committed UI in its own crate, sharing GPUI with the viewer.
#![cfg(not(test))]

// Keep the original imports local to this revision.
extern crate self as components;
include!(concat!(env!("STORYBOARD_COMPONENTS"), "/lib.rs"));

#[cfg(storyboard_app)]
extern crate self as app;
#[cfg(storyboard_app)]
include!(env!("STORYBOARD_APP"));

// Git archives from before the catalog split use both parsers in their Go fixtures.
use {tree_sitter as _, tree_sitter_go as _};

pub const COMMIT: Option<&str> = option_env!("STORYBOARD_COMMIT");

#[allow(dead_code, clippy::all)]
mod catalog {
    include!(concat!(env!("STORYBOARD_SRC"), "/catalog.rs"));
}
#[allow(dead_code, clippy::all)]
mod stories {
    include!(concat!(env!("STORYBOARD_SRC"), "/stories/mod.rs"));
}

#[cfg(not(storyboard_legacy))]
pub use catalog::{Gallery, Story};
#[cfg(not(storyboard_legacy))]
type Before = Gallery;
#[cfg(not(storyboard_legacy))]
const PROJECT: Option<storyboard::Project<'static>> = None;

#[cfg(not(storyboard_legacy))]
mod design {
    include!(concat!(env!("STORYBOARD_SRC"), "/design/mod.rs"));
}
#[cfg(not(storyboard_legacy))]
mod previews {
    include!(concat!(env!("STORYBOARD_SRC"), "/previews/mod.rs"));
}

#[cfg(storyboard_legacy)]
include!("baseline/legacy.rs");
