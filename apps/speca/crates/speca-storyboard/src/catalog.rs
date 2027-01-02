use crate::{design, stories};
use components::Icon;
use gpui::{AnyElement, App, Hsla, IntoElement};
use storyboard::{Catalog, Project, Theme};

pub struct Speca;
pub type Gallery = storyboard::Gallery<Speca>;
pub type Story = storyboard::Story<Speca>;

impl Catalog for Speca {
    type Icon = Icon;
    type Before = crate::Before;
    const STORIES: &'static [Story] = stories::STORIES;
    const DEFAULT: &'static Story = stories::DEFAULT;
    const TITLE: &'static str = "Speca Storyboard";
    const PROJECT: Option<Project<'static>> = crate::PROJECT;

    fn icon(icon: Icon, size: f32, color: Hsla) -> AnyElement {
        icon.render(size, color).into_any_element()
    }

    fn theme(dark: bool) -> Theme {
        design::palette(dark)
    }

    fn init(cx: &App) {
        components::load_fonts(cx);
    }

    fn source_path(file: &str) -> Option<(&'static str, &str)> {
        let (_, relative) = file.rsplit_once("crates/")?;
        Some(("apps/speca/crates/", relative))
    }
}
