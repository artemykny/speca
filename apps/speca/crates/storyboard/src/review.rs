mod overlay;
mod snapshot;
mod sources;

use crate::{Gallery, preview::tool, sidebar::action};
use components::{Icon, Spinner, Tabs, Theme};
use gpui::{Context, Div, FontWeight, Stateful, Task, Window, div, prelude::*, px};
use snapshot::{Baseline, Comparison, Settings};
use std::{collections::HashSet, sync::Arc, time::Duration};

#[derive(Default)]
pub(super) struct Changes {
    pub sources: HashSet<String>,
    pub previews: HashSet<String>,
    pub scanning: bool,
    pub error: Option<String>,
    baseline: Option<Arc<Baseline>>,
    selected: Option<Selection>,
    selection_changed: bool,
}

struct Selection {
    settings: Settings,
    head: String,
    modified: u64,
    images: Comparison,
}

impl Changes {
    pub fn reason(&self, name: &str) -> Option<&'static str> {
        match (self.sources.contains(name), self.previews.contains(name)) {
            (true, true) => Some("Source and preview changed"),
            (true, false) => Some("Source changed"),
            (false, true) => Some("Preview changed"),
            (false, false) => None,
        }
    }
}

pub(super) struct Review {
    images: Option<Result<Comparison, String>>,
    view: usize,
    split: f32,
    dragging: bool,
    rendering: bool,
    watch: Task<()>,
}

fn button(label: &'static str, icon: Icon, t: Theme) -> Stateful<Div> {
    action(label, label, t)
        .h(px(30.))
        .px_2()
        .gap(px(6.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .child(icon.render(16., t.muted_foreground))
        .child(label)
        .debug_selector(move || label.to_owned())
}

impl Gallery {
    pub fn scan_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.changes.scanning {
            return;
        }
        if self.stage_bounds.get().size.width <= px(0.) {
            cx.on_next_frame(window, Self::scan_changes);
            return;
        }
        let requests = Settings::startup(self, window);
        self.changes.scanning = true;
        self.changes.error = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (head, modified, sources) = cx
                .background_spawn(async {
                    let (head, modified) = snapshot::revision();
                    let sources = sources::changed(snapshot::workspace(), &head);
                    (head, modified, sources)
                })
                .await;
            // Direct edits are available while the two catalogs render.
            if this
                .update(cx, |g, cx| {
                    match sources {
                        Ok(names) => g.changes.sources = names,
                        Err(error) => {
                            g.changes.sources.clear();
                            g.changes.error = Some(format!("Cannot check sources. {error}"));
                        }
                    }
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            let commit = head.clone();
            let baseline = cx
                .background_spawn(async move {
                    Baseline::open(commit, modified, requests).map(Arc::new)
                })
                .await;
            let result = match baseline {
                Ok(baseline) => {
                    // Individual pairs become available while the rest are still rendering.
                    if this
                        .update(cx, |g, _| {
                            g.changes.baseline = Some(baseline.clone());
                            g.changes.selected = None;
                        })
                        .is_err()
                    {
                        return;
                    }
                    let render = |before| {
                        let source = baseline.clone();
                        cx.background_spawn(async move { source.warm(before) })
                    };
                    let before = render(true);
                    let after = render(false);
                    let source = baseline.clone();
                    let previews = cx
                        .background_spawn(async move { snapshot::changed_previews(&source) })
                        .await;
                    if let Ok(names) = &previews {
                        let _ = this.update(cx, |g, cx| {
                            g.changes.previews.clone_from(names);
                            cx.notify();
                        });
                    }
                    let before = before.await;
                    let after = after.await;
                    cx.background_spawn(async move {
                        let mut names = previews?;
                        before?;
                        after?;
                        names.extend(baseline.native_changes()?);
                        anyhow::ensure!(
                            snapshot::revision() == (head, modified),
                            "Files changed during the scan."
                        );
                        Ok::<_, anyhow::Error>(names)
                    })
                    .await
                }
                Err(error) => Err(error),
            };
            let _ = this.update_in(cx, |g, window, cx| {
                g.changes.scanning = false;
                match result {
                    Ok(names) => {
                        g.changes.previews = names;
                        g.prepare_selection(window, cx);
                    }
                    Err(error) => {
                        g.changes.error.get_or_insert_with(|| format!("{error:#}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    // Decode just the visible pair ahead of the click, keeping memory bounded.
    fn prepare_selection(&self, window: &Window, cx: &Context<Self>) {
        let Some(source) = self.changes.baseline.clone() else {
            return;
        };
        if self.review.is_some() {
            return;
        }
        let settings = Settings::new(self, window);
        cx.spawn_in(window, async move |this, cx| {
            let selected = cx
                .background_spawn(async move { source.preload(settings) })
                .await;
            if let Some(selected) = selected {
                let _ = this.update_in(cx, |g, window, _| {
                    if g.review.is_none() && Settings::new(g, window) == selected.settings {
                        g.changes.selected = Some(selected);
                    }
                });
            }
        })
        .detach();
    }

    pub fn preview_changed(&mut self) {
        self.picked = None;
        self.changes.selection_changed = true;
        if let Some(review) = &mut self.review {
            review.images = None;
            review.dragging = false;
            review.rendering = false;
            review.watch = Task::ready(());
        }
    }

    pub fn sync_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.changes.selection_changed) {
            return;
        }
        // Schedule during layout so the new stage bounds are available on the next frame.
        cx.on_next_frame(window, |g, window, cx| {
            if let Some(review) = &mut g.review {
                review.watch = Self::watch(window, cx, false);
            } else {
                g.prepare_selection(window, cx);
            }
        });
    }

    pub fn review_tools(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_none()
            .gap_1()
            .child(
                button("Select", Icon::Button, self.theme)
                    .aria_label("Select component")
                    .on_click(cx.listener(|g, _, window, cx| g.start_picking(window, cx))),
            )
            .child(
                button("Compare", Icon::GitDiff, self.theme)
                    .on_click(cx.listener(|g, _, window, cx| g.compare(window, cx))),
            )
    }

    fn watch(window: &Window, cx: &Context<Self>, mut refresh: bool) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            let mut last = None;
            loop {
                let (head, modified) = cx.background_spawn(async { snapshot::revision() }).await;
                let Ok((settings, prepared, previous)) = this.update_in(cx, |g, window, _| {
                    let settings = Settings::new(g, window);
                    let prepared = g.changes.baseline.clone().filter(|b| b.head == head);
                    let previous = g
                        .changes
                        .selected
                        .as_ref()
                        .filter(|s| s.head == head && s.settings == settings)
                        .map(|s| (s.modified, s.images.clone()));
                    (settings, prepared, previous)
                }) else {
                    return;
                };
                let key = (settings, head, modified);
                if last.as_ref() != Some(&key) {
                    let settings = key.0.clone();
                    let head = key.1.clone();
                    let cached = cx
                        .background_spawn(async move {
                            let source = match prepared {
                                Some(source) => source,
                                None => Arc::new(Baseline::open(head, modified, Vec::new())?),
                            };
                            let frames = source.frames(&settings, modified, refresh, previous);
                            Ok::<_, anyhow::Error>((source, frames))
                        })
                        .await;
                    let result = match cached {
                        Ok((source, frames)) => {
                            let render = !frames.complete();
                            if render {
                                let _ = this.update(cx, |g, cx| {
                                    if g.changes
                                        .baseline
                                        .as_ref()
                                        .is_none_or(|b| b.head != source.head)
                                    {
                                        g.changes.baseline = Some(source.clone());
                                    }
                                    if let Some(review) = &mut g.review {
                                        review.images = None;
                                        review.rendering = true;
                                        cx.notify();
                                    }
                                });
                            }
                            let (settings, head, modified) = key.clone();
                            let (images, valid) = cx
                                .background_spawn(async move {
                                    let images = frames.finish(&settings, &source);
                                    (images, !render || snapshot::revision() == (head, modified))
                                })
                                .await;
                            if !valid {
                                continue;
                            }
                            images
                        }
                        Err(error) => Err(error),
                    };
                    refresh = false;
                    let installed = this.update_in(cx, |g, window, cx| {
                        if key.0 != Settings::new(g, window) {
                            return false;
                        }
                        if let Some(review) = &mut g.review {
                            if let Ok(images) = &result {
                                g.changes.selected = Some(Selection {
                                    settings: key.0.clone(),
                                    head: key.1.clone(),
                                    modified,
                                    images: images.clone(),
                                });
                            }
                            review.images = Some(result.map_err(|error| format!("{error:#}")));
                            review.rendering = false;
                            cx.notify();
                        }
                        true
                    });
                    if !matches!(installed, Ok(true)) {
                        continue;
                    }
                    last = Some(key);
                }
                cx.background_executor()
                    .timer(Duration::from_millis(800))
                    .await;
            }
        })
    }

    fn compare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picked = None;
        let watch = Self::watch(window, cx, self.review.is_some());
        let (view, split) = self.review.as_ref().map_or((1, 0.5), |r| (r.view, r.split));
        self.review = Some(Review {
            images: None,
            view,
            split,
            dragging: false,
            rendering: false,
            watch,
        });
        window.focus(&self.focus, cx);
        cx.notify();
    }
}

impl Review {
    pub fn toolbar(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        let bar = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .text_size(px(13.));
        let bar = match &self.images {
            None if !self.rendering => bar,
            None => bar
                .child(Spinner::new().render(t))
                .child("Rendering HEAD and the working tree…"),
            Some(Err(_)) => bar.child("Comparison unavailable"),
            Some(Ok(images)) if images.before.is_none() => {
                bar.child(format!("New since {} · Working tree", images.commit))
            }
            Some(Ok(images)) => {
                let tabs = Tabs::new("comparison", &["Before", "Split", "After"], self.view)
                    .on_select(cx.listener(|g, index: &usize, _, cx| {
                        if let Some(review) = &mut g.review {
                            review.view = *index;
                            cx.notify();
                        }
                    }))
                    .render(t);
                bar.child(tabs).child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(t.muted_foreground)
                        .child(if images.identical {
                            format!("No visual changes since {}", images.commit)
                        } else {
                            format!("{} → Working tree", images.commit)
                        }),
                )
            }
        };
        bar.child(div().flex_1())
            .child(
                tool("Refresh comparison", Icon::ArrowClockwise, t, false)
                    .on_click(cx.listener(|g, _, w, cx| g.compare(w, cx))),
            )
            .child(
                tool("Close comparison", Icon::Close, t, false).on_click(cx.listener(
                    |g, _, w, cx| {
                        g.review = None;
                        w.focus(&g.focus, cx);
                        cx.notify();
                    },
                )),
            )
    }
}
