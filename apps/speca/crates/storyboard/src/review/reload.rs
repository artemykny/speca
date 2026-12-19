use super::{View, button, snapshot};
use crate::{
    Gallery, StoryState,
    catalog::Control,
    preview::{Tooltip, tool},
    stories::STORIES,
};
use anyhow::{Context as _, Result};
use components::{Icon, Spinner, Theme};
use gpui::{Bounds, Context, Div, Pixels, Task, Window, div, prelude::*};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, env, path::PathBuf, process::Command, time::Duration};

// Both revisions are native Rust code. Only replace the running window after
// Cargo succeeds, and let the reviewer decide when to discard live input.
pub(super) enum Status {
    Current,
    Stale,
    Building,
    Failed(String),
}

impl Status {
    pub fn button(&self, theme: Theme, cx: &Context<Gallery>) -> Div {
        let bar = div().flex().flex_none().items_center().gap_2();
        let refresh = match self {
            Self::Current => tool(
                "Rebuild and reopen comparison",
                Icon::ArrowClockwise,
                theme,
                false,
            ),
            Self::Stale => button("Rebuild", Icon::ArrowClockwise, theme),
            Self::Building => return bar.child(Spinner::new().render(theme)).child("Rebuilding…"),
            Self::Failed(message) => {
                let detail =
                    gpui::SharedString::from(message.chars().take(360).collect::<String>());
                button("Retry build", Icon::Warning, theme)
                    .text_color(theme.destructive)
                    .tooltip(move |_, cx| cx.new(|_| Tooltip(detail.clone(), theme)).into())
            }
        };
        bar.child(refresh.on_click(cx.listener(|g, _, window, cx| g.rebuild(window, cx))))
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
                        || storyboard_before::COMMIT.is_some_and(|commit| commit != head);
                    if changed && let Some(review) = &mut g.review {
                        review.reload = Status::Stale;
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
        let Some(review) = &mut self.review else {
            return;
        };
        review.reload = Status::Building;
        review.task = cx.spawn_in(window, async move |this, cx| {
            let binary = cx.background_spawn(async { build() }).await;
            let _ = this.update_in(cx, |g, window, cx| {
                let Some(review) = &g.review else { return };
                let session = Session::capture(g, window, review.view, review.split);
                let result = binary.and_then(|binary| {
                    Command::new(binary)
                        .arg("--compare")
                        .arg(serde_json::to_string(&session)?)
                        .spawn()
                        .context("Cannot reopen Storyboard")
                });
                match result {
                    Ok(_) => cx.quit(),
                    Err(error) => {
                        g.review.as_mut().unwrap().reload = Status::Failed(format!("{error:#}"));
                        cx.notify();
                    }
                }
            });
        });
        cx.notify();
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Session {
    pub bounds: Bounds<Pixels>,
    story: String,
    case: Option<String>,
    controls: HashMap<String, Value>,
    dark: bool,
    grid: bool,
    expanded: bool,
    sidebar: bool,
    view: View,
    split: f32,
}

impl Session {
    pub fn from_args() -> Option<Self> {
        let mut args = env::args().skip(1);
        if args.next()? != "--compare" {
            return None;
        }
        serde_json::from_str(&args.next()?).ok()
    }

    fn capture(g: &Gallery, window: &Window, view: View, split: f32) -> Self {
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
            bounds: window.window_bounds().get_bounds(),
            story: story.name.to_owned(),
            case: story.cases.get(g.story.case).map(|s| s.to_string()),
            controls,
            dark: g.theme.dark,
            grid: g.grid,
            expanded: g.expanded,
            sidebar: g.show_sidebar,
            view,
            split,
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
        g.expanded = self.expanded;
        g.show_sidebar = self.sidebar;
        g.clear_search();
        g.compare(window, cx);
        if let Some(review) = &mut g.review {
            review.view = self.view;
            review.inspect_before = self.view == View::Before;
            review.split = self.split.clamp(0.01, 0.99);
        }
    }
}

#[cfg(test)]
#[gpui::test]
fn reopened_comparison_restores_selection_and_controls(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = crate::tests::focus_story(cx, "Button");
    let saved = window.update(|window, cx| {
        gallery.update(cx, |g, _| {
            g.story.set("Size", 3);
            g.story.set("Disabled", 1);
            g.story.log("Clicked");
            g.theme = Theme::dark();
            g.grid = true;
            serde_json::to_string(&Session::capture(g, window, View::Before, 0.3)).unwrap()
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
        assert_eq!(g.story.definition.name, "Button");
        assert_eq!(g.story.value("Size"), 3);
        assert!(g.story.enabled("Disabled"));
        assert!(g.story.actions.is_empty());
        let review = g.review.as_ref().unwrap();
        assert_eq!(review.split, 0.3);
        if storyboard_before::COMMIT.is_some() {
            let before = g.inspected_before().unwrap().read(cx);
            assert_eq!(before.choice("Size"), Some("Large"));
            assert_eq!(before.enabled("Disabled"), Some(true));
        }
    });
}
