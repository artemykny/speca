mod overlay;
mod reload;
mod snapshot;
mod sources;

use crate::{
    Gallery, Story, StoryState,
    catalog::{Control, composition_name},
    preview::tool,
    sidebar::action,
};
use baseline::Gallery as Before;
use components::{Icon, Tabs, Theme};
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, FontWeight, Role, Stateful, Subscription,
    Window, div, prelude::*, px,
};
pub(super) use reload::{BuildStatus, Session};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Default)]
pub(super) struct Changes {
    pub sources: HashSet<String>,
    pub previews: HashSet<String>,
    pub scanning: bool,
    pub error: Option<String>,
    initial_revision: Option<u64>,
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

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
enum View {
    Before,
    Split,
    After,
}

pub(super) struct Review {
    before: Option<Entity<Before>>,
    view: View,
    _watch: gpui::Task<()>,
    split: f32,
    dragging: bool,
    inspect_before: bool,
    before_focus: PanelFocus,
    after_focus: PanelFocus,
}

struct PanelFocus {
    handle: FocusHandle,
    _listener: Subscription,
}

impl PanelFocus {
    fn new(before: bool, window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let handle = cx.focus_handle();
        let listener = cx.on_focus_in(&handle, window, move |g, _, cx| g.inspect(before, cx));
        Self {
            handle,
            _listener: listener,
        }
    }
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
        if self.empty_section.is_none() && self.stage_bounds().size.width <= px(0.) {
            cx.on_next_frame(window, Self::scan_changes);
            return;
        }
        let requests = snapshot::requests(self, window);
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
                    g.changes.initial_revision.get_or_insert(modified);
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
            let result = cx
                .background_spawn(async move {
                    let names = snapshot::changed_previews(requests)?;
                    anyhow::ensure!(
                        snapshot::revision() == (head, modified),
                        "Files changed during the scan."
                    );
                    Ok::<_, anyhow::Error>(names)
                })
                .await;
            let _ = this.update(cx, |g, cx| {
                g.changes.scanning = false;
                match result {
                    Ok(names) => g.changes.previews = names,
                    Err(error) => {
                        g.changes.error.get_or_insert_with(|| format!("{error:#}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn set_story(&mut self, story: &'static Story, case: usize, cx: &mut Context<Self>) {
        self.picked = None;
        self.story = StoryState::new(story, case);
        self.show_actions = false;
        self.update_comparison(cx);
        cx.notify();
    }

    pub fn set_structure(&mut self, structure: bool, cx: &mut Context<Self>) {
        if !self.story.definition.composable || self.structure == structure {
            return;
        }
        self.structure = structure;
        self.picked = None;
        self.update_comparison(cx);
        cx.notify();
    }

    fn update_comparison(&mut self, cx: &mut Context<Self>) {
        if let Some(review) = &mut self.review {
            review.before = self.story.before(self.theme, self.grid, self.structure, cx);
            review.dragging = false;
            review.inspect_before = review.view == View::Before;
        }
    }

    pub fn set_control(&mut self, control: &Control, value: usize, cx: &mut Context<Self>) {
        self.picked = None;
        self.story.set(control.name(), value);
        if let Some(before) = self.review.as_ref().and_then(|r| r.before.as_ref()) {
            before.update(cx, |before, _| control.apply(before, value));
        }
        cx.notify();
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

    fn compare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picked = None;
        self.review = Some(Review {
            before: self.story.before(self.theme, self.grid, self.structure, cx),
            view: View::Split,
            _watch: Self::watch(cx),
            split: 0.5,
            dragging: false,
            inspect_before: false,
            before_focus: PanelFocus::new(true, window, cx),
            after_focus: PanelFocus::new(false, window, cx),
        });
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn preview_stage(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let after = self.stage(window, cx);
        let Some(review) = &self.review else {
            return after.into_any_element();
        };
        let Some(before) = &review.before else {
            return after.into_any_element();
        };

        // Build both stages every frame to retain keyed editor state across tabs.
        // Only visible stages participate in layout, focus and hit testing.
        let before = before.update(cx, |before, cx| {
            before.set_appearance(self.theme.dark, self.grid);
            before.render(window, cx).into_any_element()
        });
        let panel = |is_before, focus: &PanelFocus| {
            let label = if is_before { "Before" } else { "After" };
            div()
                .id(label)
                .track_focus(&focus.handle)
                .role(Role::Group)
                .aria_label(label)
                .flex()
                .flex_col()
                .size_full()
                .capture_any_mouse_down(cx.listener(move |g, _, _, cx| g.inspect(is_before, cx)))
        };
        let before = panel(true, &review.before_focus).child(before);
        let after = panel(false, &review.after_focus).child(after);
        match review.view {
            View::Before => before.into_any_element(),
            View::After => after.into_any_element(),
            View::Split => {
                overlay::split(before, after, review.split, self.theme, cx).into_any_element()
            }
        }
    }

    fn inspect(&mut self, before: bool, cx: &mut Context<Self>) {
        if let Some(review) = &mut self.review
            && review.inspect_before != before
        {
            review.inspect_before = before;
            cx.notify();
        }
    }

    pub fn inspected_before(&self) -> Option<&Entity<Before>> {
        let review = self.review.as_ref()?;
        review.before.as_ref().filter(|_| review.inspect_before)
    }

    pub fn control_value(&self, control: &Control, cx: &App) -> usize {
        let current = self.story.value(control.name());
        let Some(before) = self.inspected_before() else {
            return current;
        };
        let before = before.read(cx);
        match *control {
            Control::Choice(name, options, _) => before
                .choice(name)
                .and_then(|label| options.iter().position(|&s| s == label)),
            Control::Toggle(name, _) => before.enabled(name).map(usize::from),
        }
        .unwrap_or(current)
    }
}

impl Control {
    fn name(&self) -> &'static str {
        match *self {
            Self::Choice(name, ..) | Self::Toggle(name, _) => name,
        }
    }

    fn apply(&self, before: &mut Before, value: usize) {
        match *self {
            Self::Choice(name, options, _) => {
                if let Some(label) = options.get(value) {
                    before.set_choice(name, label);
                }
            }
            Self::Toggle(name, _) => before.set_enabled(name, value != 0),
        }
    }
}

impl StoryState {
    fn before(
        &self,
        theme: Theme,
        grid: bool,
        structure: bool,
        cx: &mut Context<Gallery>,
    ) -> Option<Entity<Before>> {
        let case = self.definition.cases.get(self.case).copied();
        let mut before = Before::new(
            self.definition.section.name(),
            self.definition.name,
            case,
            theme.dark,
            grid,
            self.definition.composable && structure,
        )?;
        // Private story state can contain indexes that are invalid in the other revision.
        // Only share declared controls, matching options by label.
        for control in self.definition.controls {
            control.apply(&mut before, self.value(control.name()));
        }
        let entity = cx.new(|_| before);
        cx.observe(&entity, |_, _, cx| cx.notify()).detach();
        Some(entity)
    }
}

impl Review {
    pub fn inspector_label(&self) -> Option<&'static str> {
        (self.before.is_some() && self.view == View::Split).then_some(if self.inspect_before {
            "Before"
        } else {
            "After"
        })
    }

    pub fn toolbar(&self, gallery: &Gallery, cx: &Context<Gallery>) -> Div {
        let t = gallery.theme;
        let bar = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .text_size(px(13.));
        let label = match baseline::COMMIT {
            None => "Git HEAD unavailable · Working tree".to_string(),
            Some(commit)
                if self.before.is_none()
                    && gallery.story.definition.composable
                    && Before::modes(
                        gallery.story.definition.section.name(),
                        gallery.story.definition.name,
                    )
                    .is_some_and(|modes| !modes.contains(&gallery.structure)) =>
            {
                let mode = composition_name(gallery.structure);
                format!("{mode} unavailable in {} · Working tree", &commit[..7])
            }
            Some(commit) if self.before.is_none() => {
                format!("New since {} · Working tree", &commit[..7])
            }
            Some(commit) => format!("{} → Working tree", &commit[..7]),
        };
        bar.when(self.before.is_some(), |bar| {
            bar.child(
                Tabs::new(
                    "comparison",
                    &["Before", "Split", "After"],
                    self.view as usize,
                )
                .on_select(cx.listener(|g, index: &usize, _, cx| {
                    if let Some(review) = &mut g.review {
                        review.view = [View::Before, View::Split, View::After][*index];
                        review.dragging = false;
                        if review.view != View::Split {
                            review.inspect_before = review.view == View::Before;
                        }
                        cx.notify();
                    }
                }))
                .render(t),
            )
        })
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(t.muted_foreground)
                .child(label),
        )
        .child(div().flex_1())
        .child(gallery.build_status.button(t, false, cx))
        .child(
            tool("Close comparison", Icon::Close, t, false).on_click(cx.listener(|g, _, w, cx| {
                g.review = None;
                w.focus(&g.focus, cx);
                cx.notify();
            })),
        )
    }
}

#[cfg(all(test, debug_assertions))]
mod tests;
