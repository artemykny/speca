use super::{View, button, snapshot};
use crate::{
    Catalog, Gallery, Project, StoryState, Symbol, Theme,
    catalog::Control,
    preview::{Tooltip, tool},
};
use anyhow::{Context as _, Result};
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
    pub fn button<C: Catalog>(
        &self,
        theme: Theme,
        sidebar: bool,
        cx: &Context<Gallery<C>>,
    ) -> Stateful<Div> {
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
                Symbol::ArrowClockwise,
                theme,
                false,
            ),
            Self::Current | Self::Stale => button("Rebuild", Symbol::ArrowClockwise, theme),
            Self::Building => {
                return bar
                    .role(Role::Status)
                    .aria_label("Rebuilding")
                    .child(theme.widgets.spinner(theme, 16.))
                    .child("Rebuilding…");
            }
            Self::Failed(message) => {
                let detail =
                    gpui::SharedString::from(message.chars().take(360).collect::<String>());
                button(
                    if sidebar { "Retry" } else { "Retry build" },
                    Symbol::Warning,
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

fn build(project: Project<'_>) -> Result<PathBuf> {
    let output = snapshot::run(
        project
            .cargo("build")
            .args(["--message-format=json-render-diagnostics"]),
    )?;
    // Cargo may use a custom target directory.
    output
        .lines()
        .rev()
        .find_map(|line| {
            let artifact: Value = serde_json::from_str(line).ok()?;
            (artifact["target"]["name"] == project.binary)
                .then(|| artifact["executable"].as_str().map(PathBuf::from))?
        })
        .context("Cargo did not report the Storyboard executable.")
}

impl<C: Catalog> Gallery<C> {
    pub(super) fn watch(project: Project<'static>, cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                let (head, modified) = cx.background_spawn(async move { project.revision() }).await;
                let stale = this.update(cx, |g, cx| {
                    let changed = g
                        .changes
                        .initial_revision
                        .is_some_and(|start| start != modified)
                        || project.commit.is_some_and(|commit| commit != head);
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
        let Some(project) = C::PROJECT else { return };
        if matches!(self.build_status, BuildStatus::Building) {
            return;
        }
        self.build_status = BuildStatus::Building;
        cx.spawn_in(window, async move |this, cx| {
            let binary = cx.background_spawn(async move { build(project) }).await;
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
    #[serde(default)]
    history: Vec<String>,
    controls: HashMap<String, Value>,
    dark: bool,
    grid: bool,
    #[serde(default)]
    structure: bool,
    expanded: bool,
    sidebar: bool,
    #[serde(default)]
    changed_only: bool,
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

    pub(super) fn capture<C: Catalog>(g: &Gallery<C>, window: &Window) -> Self {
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
            history: g
                .story
                .history
                .iter()
                .map(|&i| story.cases[i].to_owned())
                .collect(),
            controls,
            dark: g.theme.dark,
            grid: g.grid,
            structure: g.structure,
            expanded: g.expanded,
            sidebar: g.show_sidebar,
            changed_only: g.changed_only,
            view: g.review.as_ref().map(|r| r.view),
            split: g.review.as_ref().map_or(0.5, |r| r.split),
        }
    }

    pub fn restore<C: Catalog>(
        self,
        g: &mut Gallery<C>,
        window: &mut Window,
        cx: &mut Context<Gallery<C>>,
    ) {
        let Some(story) = C::STORIES.iter().find(|s| s.name == self.story) else {
            return;
        };
        let find_case = |label: &str| story.cases.iter().position(|&s| s == label);
        let case = self.case.as_deref().and_then(find_case);
        g.story = StoryState::new(story, case.unwrap_or_default());
        if case.is_some() && !story.choices.is_empty() {
            g.story.history = self.history.iter().filter_map(|s| find_case(s)).collect();
        }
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
        g.set_dark(self.dark);
        g.grid = self.grid;
        g.structure = self.structure;
        g.preview_size = self.preview_size;
        g.expanded = self.expanded;
        g.show_sidebar = self.sidebar;
        g.changed_only = self.changed_only && C::PROJECT.is_some();
        g.clear_search();
        if let Some(view) = self.view
            && C::PROJECT.is_some()
        {
            g.compare(window, cx);
            let review = g.review.as_mut().unwrap();
            review.view = view;
            review.inspect_before = view == View::Before;
            review.split = self.split.clamp(0.01, 0.99);
        }
    }
}
