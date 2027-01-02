mod catalog;
mod design;
mod previews;
mod sources;
mod stories;

use catalog::{Gallery, Speca, Story};

type Before = baseline::Gallery;
const PROJECT: Option<storyboard::Project<'static>> = Some(sources::PROJECT);

fn main() -> anyhow::Result<()> {
    storyboard::run::<Speca>()
}

#[cfg(test)]
type StoryState = storyboard::StoryState<Speca>;

#[cfg(test)]
mod tests;
