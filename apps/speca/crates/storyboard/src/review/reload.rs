use super::{View, button, snapshot};
use crate::{
    Gallery, StoryState,
    catalog::{Control, Section},
    preview::{Tooltip, tool},
    stories::STORIES,
};
use anyhow::{Context as _, Result};
use components::{Icon, Spinner, Theme};
use gpui::{Bounds, Context, Div, Pixels, Role, Size, Stateful, Task, Window, div, prelude::*, px};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, env, path::PathBuf, process::Command, time::Duration};

// Both rebuild buttons share one build, even if the user leaves comparison.
#[derive(Default)]
pub(crate) enum BuildStatus {
    #[default]
    Current,
    Stale,
    Building,
    Failed(String),
}

impl BuildStatus {
    pub fn button(&self, theme: Theme, sidebar: bool, cx: &Context<Gallery>) -> Stateful<Div> {
        let bar = div()
            .id(if sidebar {
                "sidebar-build"
            } else {
                "comparison-build"
            })
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .text_size(px(12.));
        let rebuild = match self {
            Self::Current if !sidebar => tool(
                "Rebuild and reopen comparison",
                Icon::ArrowClockwise,
                theme,
                false,
            ),
            Self::Current | Self::Stale => button("Rebuild", Icon::ArrowClockwise, theme),
            Self::Building => {
                return bar
                    .role(Role::Status)
                    .aria_label("Rebuilding")
                    .child(Spinner::new().render(theme))
                    .child("Rebuilding…");
            }
            Self::Failed(message) => {
                let detail =
                    gpui::SharedString::from(message.chars().take(360).collect::<String>());
                button(
                    if sidebar { "Retry" } else { "Retry build" },
                    Icon::Warning,
                    theme,
                )
                .aria_label("Retry build")
                .text_color(theme.destructive)
                .tooltip(move |_, cx| cx.new(|_| Tooltip(detail.clone(), theme)).into())
            }
        };
        bar.child(
            rebuild
                .when(sidebar, |s| {
                    s.debug_selector(|| "sidebar-rebuild".into())
                        .px_1()
                        .gap_1()
                        .text_size(px(12.))
                })
                .on_click(cx.listener(|g, _, window, cx| g.rebuild(window, cx))),
        )
    }
}

fn build() -> Result<PathBuf> {
    let output = snapshot::run(snapshot::cargo("build").args([
        "--bin",
        "storyboard",
        "--message-format=json-render-diagnostics",
    ]))?;
    // Cargo may use a custom target directory.
    output
        .lines()
        .rev()
        .find_map(|line| {
            let artifact: Value = serde_json::from_str(line).ok()?;
            (artifact["target"]["name"] == "storyboard")
                .then(|| artifact["executable"].as_str().map(PathBuf::from))?
        })
        .context("Cargo did not report the Storyboard executable.")
}

impl Gallery {
    pub(super) fn watch(cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                let (head, modified) = cx.background_spawn(async { snapshot::revision() }).await;
                let stale = this.update(cx, |g, cx| {
                    let changed = g
                        .changes
                        .initial_revision
                        .is_some_and(|start| start != modified)
                        || baseline::COMMIT.is_some_and(|commit| commit != head);
                    if changed && matches!(g.build_status, BuildStatus::Current) {
                        g.build_status = BuildStatus::Stale;
                        cx.notify();
                    }
                    changed
                });
                if !matches!(stale, Ok(false)) {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(800))
                    .await;
            }
        })
    }

    fn rebuild(&mut self, window: &Window, cx: &mut Context<Self>) {
        if matches!(self.build_status, BuildStatus::Building) {
            return;
        }
        self.build_status = BuildStatus::Building;
        cx.spawn_in(window, async move |this, cx| {
            let binary = cx.background_spawn(async { build() }).await;
            let _ = this.update_in(cx, |g, window, cx| {
                let result = binary.and_then(|binary| {
                    let session = Session::capture(g, window);
                    Command::new(binary)
                        .arg(if session.view.is_some() {
                            "--compare"
                        } else {
                            "--restore"
                        })
                        .arg(serde_json::to_string(&session)?)
                        .spawn()
                        .context("Cannot reopen Storyboard")
                });
                match result {
                    Ok(_) => cx.quit(),
                    Err(error) => {
                        g.build_status = BuildStatus::Failed(format!("{error:#}"));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Session {
    pub bounds: Bounds<Pixels>,
    #[serde(default)]
    preview_size: Size<Option<Pixels>>,
    story: String,
    case: Option<String>,
    controls: HashMap<String, Value>,
    dark: bool,
    grid: bool,
    #[serde(default)]
    structure: bool,
    expanded: bool,
    sidebar: bool,
    #[serde(default)]
    changed_only: bool,
    empty_section: Option<String>,
    view: Option<View>,
    split: f32,
}

impl Session {
    pub fn from_args() -> Option<Self> {
        let mut args = env::args().skip(1);
        if !matches!(args.next()?.as_str(), "--compare" | "--restore") {
            return None;
        }
        serde_json::from_str(&args.next()?).ok()
    }

    fn capture(g: &Gallery, window: &Window) -> Self {
        let story = g.story.definition;
        let controls = story
            .controls
            .iter()
            .map(|control| {
                let name = control.name();
                let value = match control {
                    Control::Choice(_, options, _) => json!(options.get(g.story.value(name))),
                    Control::Toggle(..) => json!(g.story.enabled(name)),
                };
                (name.to_owned(), value)
            })
            .collect();
        Self {
            // macOS reports the whole frame but opens a window at the requested content size.
            bounds: match window.window_bounds() {
                #[cfg(target_os = "macos")]
                gpui::WindowBounds::Windowed(frame) => {
                    Bounds::new(frame.origin, window.viewport_size())
                }
                bounds => bounds.get_bounds(),
            },
            preview_size: g.preview_size,
            story: story.name.to_owned(),
            case: story.cases.get(g.story.case).map(|s| s.to_string()),
            controls,
            dark: g.theme.dark,
            grid: g.grid,
            structure: g.structure,
            expanded: g.expanded,
            sidebar: g.show_sidebar,
            changed_only: g.changed_only,
            empty_section: g.empty_section.map(|s| s.name().to_owned()),
            view: g.review.as_ref().map(|r| r.view),
            split: g.review.as_ref().map_or(0.5, |r| r.split),
        }
    }

    pub fn restore(self, g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) {
        let Some(story) = STORIES.iter().find(|s| s.name == self.story) else {
            return;
        };
        let case = story
            .cases
            .iter()
            .position(|&s| Some(s) == self.case.as_deref())
            .unwrap_or_default();
        g.story = StoryState::new(story, case);
        for control in story.controls {
            let name = control.name();
            let Some(saved) = self.controls.get(name) else {
                continue;
            };
            let value = match control {
                Control::Choice(_, options, _) => options.iter().position(|&s| s == saved),
                Control::Toggle(..) => saved.as_bool().map(usize::from),
            };
            if let Some(value) = value {
                g.story.set(name, value);
            }
        }
        g.theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        g.grid = self.grid;
        g.structure = self.structure;
        g.preview_size = self.preview_size;
        g.expanded = self.expanded;
        g.show_sidebar = self.sidebar;
        g.changed_only = self.changed_only;
        g.clear_search();
        if let Some(section) = Section::ALL
            .into_iter()
            .find(|s| Some(s.name()) == self.empty_section.as_deref())
        {
            g.select_section(section, window, cx);
        } else if let Some(view) = self.view {
            g.compare(window, cx);
            let review = g.review.as_mut().unwrap();
            review.view = view;
            review.inspect_before = view == View::Before;
            review.split = self.split.clamp(0.01, 0.99);
        }
    }
}

#[cfg(test)]
#[gpui::test]
fn rebuild_restores_the_preview_without_entering_comparison(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = crate::tests::focus_story(cx, "Button");
    let session = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.expanded = false;
            g.set_story(g.story.definition, 1, cx);
            g.preview_size.height = Some(px(300.));
            g.changed_only = true;
            serde_json::to_string(&Session::capture(g, window)).unwrap()
        })
    });
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        serde_json::from_str::<Session>(&session)
            .unwrap()
            .restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    restored.read_with(cx, |g, _| {
        assert!(g.review.is_none());
        assert!(g.changed_only && g.show_sidebar && !g.expanded);
        assert_eq!(g.story.definition.name, "Button");
        assert_eq!(g.story.case, 1);
        assert_eq!(g.stage_bounds().size.height, px(300.));
    });
}

#[cfg(test)]
#[gpui::test]
fn rebuilt_comparison_restores_the_composition_and_case(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = crate::tests::focus_story(cx, "Window layout");
    let saved = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.set_story(g.story.definition, 1, cx);
            g.set_structure(true, cx);
            g.theme = Theme::dark();
            g.preview_size = gpui::size(Some(px(900.)), Some(px(470.)));
            g.compare(window, cx);
            serde_json::to_string(&Session::capture(g, window)).unwrap()
        })
    });
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        serde_json::from_str::<Session>(&saved)
            .unwrap()
            .restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    restored.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.name, "Window layout");
        assert!(g.structure && g.theme.dark);
        assert_eq!(g.story.case, 1);
        assert_eq!(g.stage_bounds().size, gpui::size(px(900.), px(470.)));
        assert!(g.review.as_ref().unwrap().view == View::Split);
    });
}

#[cfg(test)]
#[gpui::test]
fn rebuilt_screen_restores_its_preview_for_scanning(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = cx.add_window_view(Gallery::new);
    let session = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.select_section(Section::Screens, window, cx);
            Session::capture(g, window)
        })
    });
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        session.restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        let reopened = restored.read(cx);
        assert!(reopened.empty_section.is_none());
        assert_eq!(reopened.story.definition.name, "Entity");
        assert!(reopened.review.is_none());
        assert!(
            reopened
                .stage_sizes(window)
                .iter()
                .all(|(_, size)| size.width > px(0.) && size.height > px(0.))
        );
    });
}

#[cfg(test)]
#[gpui::test]
fn reopened_comparison_restores_selection_and_controls(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = crate::tests::focus_story(cx, "Button");
    let saved = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.story.set("Size", 3);
            g.story.set("Disabled", 1);
            g.story.log("Clicked");
            g.theme = Theme::dark();
            g.preview_size.width = Some(gpui::px(320.));
            g.grid = true;
            g.compare(window, cx);
            let review = g.review.as_mut().unwrap();
            review.view = View::Before;
            review.split = 0.3;
            serde_json::to_string(&Session::capture(g, window)).unwrap()
        })
    });
    let session: Session = serde_json::from_str(&saved).unwrap();
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        session.restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    restored.read_with(cx, |g, cx| {
        assert!(g.theme.dark && g.grid && g.expanded);
        assert_eq!(g.preview_size, gpui::size(Some(gpui::px(320.)), None));
        assert_eq!(g.story.definition.name, "Button");
        assert_eq!(g.story.value("Size"), 3);
        assert!(g.story.enabled("Disabled"));
        assert!(g.story.actions.is_empty());
        let review = g.review.as_ref().unwrap();
        assert_eq!(review.split, 0.3);
        if baseline::COMMIT.is_some() {
            let before = g.inspected_before().unwrap().read(cx);
            assert_eq!(before.choice("Size"), Some("Large"));
            assert_eq!(before.enabled("Disabled"), Some(true));
        }
    });
}
