mod block;
mod diff;
mod question;

use std::{
    cell::{Cell, OnceCell},
    collections::{HashMap, HashSet},
};

use components::{
    Button, ButtonSize, Icon, Item, ItemSize, OverlaySide, Placement, ScrollArea, Theme, Tooltip,
    UiText,
};
use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, Role, ScrollHandle, SharedString,
    StyleRefinement, Window, container_query, div, prelude::*, px, relative,
};

use super::{entity_view::markdown_preview, window_layout};
use crate::{
    WorkspaceScreen,
    entities::file_name,
    models::plan::{Plan, Question},
};

#[derive(Clone)]
enum Answer {
    Suggested(usize),
    Custom(SharedString),
}

#[derive(Default)]
pub(crate) struct State {
    entries: OnceCell<Vec<Entry>>,
    scroll: ScrollHandle,
    outline: ScrollHandle,
    highlighted: Cell<Option<usize>>,
    collapsed: HashSet<&'static str>,
    full: HashSet<&'static str>,
    drafts: HashMap<&'static str, Answer>,
    answers: HashMap<&'static str, Answer>,
}

impl State {
    fn answer(&self, id: &str) -> Option<&Answer> {
        self.answers
            .get(id)
            .filter(|_| !self.drafts.contains_key(id))
    }

    pub(crate) fn open_questions(&self, plan: Plan) -> usize {
        plan.sections
            .iter()
            .flat_map(|section| section.questions)
            .filter(|question| self.answer(question.id).is_none())
            .count()
    }

    fn entries(&self, plan: Plan) -> &[Entry] {
        self.entries.get_or_init(|| contents(plan))
    }

    fn current(&self) -> usize {
        let end = self.scroll.max_offset().y;
        if end > px(0.) && -self.scroll.offset().y >= end {
            return self.scroll.children_count().saturating_sub(1);
        }
        let top = self.scroll.top_item();
        // Adjacent items share an edge. Prefer the one starting at the viewport's top.
        let above = self.scroll.bounds_for_item(top).is_some_and(|bounds| {
            bounds.bottom() + self.scroll.offset().y <= self.scroll.bounds().top()
        });
        top + usize::from(above)
    }
}

fn column() -> Div {
    div().flex().flex_col().flex_none().min_w_0()
}

fn measure() -> Div {
    column().w_full().max_w(px(680.))
}

struct Entry {
    title: SharedString,
    target: usize,
    narration: block::Rows,
    questions: &'static [Question],
    files: Vec<diff::Patch>,
}

impl Entry {
    fn contains(&self, item: usize) -> bool {
        (self.target..=self.target + self.questions.len() + self.files.len()).contains(&item)
    }

    fn question_targets(&self) -> impl Iterator<Item = (usize, &'static Question)> + use<> {
        (self.target + 1..).zip(self.questions)
    }

    fn file_targets(&self) -> impl Iterator<Item = (usize, &diff::Patch)> {
        (self.target + 1 + self.questions.len()..).zip(&self.files)
    }
}

// Keep questions and files addressable even when the diffs are folded.
fn contents(plan: Plan) -> Vec<Entry> {
    let mut entries = vec![Entry {
        title: "Overview".into(),
        target: 0,
        narration: block::Rows::default(),
        questions: &[],
        files: Vec::new(),
    }];
    let mut target = 1;
    for (i, section) in plan.sections.iter().enumerate() {
        entries.push(Entry {
            title: format!("{}. {}", i + 1, section.title).into(),
            target,
            narration: block::Rows::default(),
            questions: section.questions,
            files: section.files.iter().map(diff::Patch::new).collect(),
        });
        target += 1 + section.questions.len() + section.files.len();
    }
    entries
}

fn jump(g: &WorkspaceScreen, index: usize, cx: &mut Context<WorkspaceScreen>) {
    g.session().plan.scroll.scroll_to_top_of_item(index);
    cx.notify();
}

pub fn expand_diffs(g: &mut WorkspaceScreen, plan: Plan) {
    let state = &mut g.session_mut().plan;
    state.collapsed.clear();
    state.full.extend(plan.files().map(|file| file.path));
}

fn diff_toggle(
    g: &WorkspaceScreen,
    plan: Plan,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    let t = g.theme;
    let state = &g.session().plan;
    let collapse = plan
        .files()
        .any(|file| !state.collapsed.contains(file.path));
    let (label, icon) = if collapse {
        ("Collapse diffs", Icon::Collapse)
    } else {
        ("Expand diffs", Icon::Expand)
    };
    let toggle = Button::icon_action("toggle-diffs", label, icon.render(14., t.muted_foreground))
        .size(ButtonSize::IconExtraSmall)
        .on_click(cx.listener(move |g, _, _, cx| {
            let current = g.session().plan.current();
            if collapse {
                g.session_mut()
                    .plan
                    .collapsed
                    .extend(plan.files().map(|file| file.path));
            } else {
                expand_diffs(g, plan);
            }
            jump(g, current, cx);
        }))
        .render(t)
        .debug_selector(|| "plan-toggle-diffs".into());
    Tooltip::new("plan-toggle", toggle, label)
        .placement(Placement::new(OverlaySide::Left))
        .render(t, window, cx)
}

fn introduction(plan: Plan, t: Theme) -> Div {
    measure()
        .pt(px(24.))
        .gap(px(8.))
        .debug_selector(move || format!("plan-{}", plan.name))
        .child(
            div()
                .id("plan-title")
                .role(Role::Heading)
                .aria_level(1)
                .aria_label(plan.name)
                .text_size(px(24.))
                .line_height(px(31.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(plan.name),
        )
        .child(markdown_preview(plan.summary, t))
}

const FILE_GAP: f32 = 12.;

pub(crate) fn render(
    g: &WorkspaceScreen,
    plan: Plan,
    bottom_inset: f32,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let state = &g.session().plan;
    let mut body = ScrollArea::new("plan-scroll", &state.scroll)
        .auto_hide(true)
        .child(introduction(plan, t));
    let entries = state.entries(plan);
    for (index, section) in plan.sections.iter().enumerate() {
        let entry = &entries[index + 1];
        let narration = measure()
            .pt(px(26.))
            .debug_selector(move || format!("plan-section-{index}"))
            .child(
                div()
                    .id(("section", index))
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(section.title)
                    .flex()
                    .gap(px(7.))
                    .heading_text()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(
                        div()
                            .flex_none()
                            .text_color(t.muted_foreground)
                            .child(format!("{}.", index + 1)),
                    )
                    .child(div().min_w_0().flex_1().child(section.title)),
            )
            .child(
                column()
                    .pt(px(6.))
                    .child(entry.narration.render(1, move |_| {
                        column().w_full().child(
                            markdown_preview(section.narration, t)
                                .debug_selector(move || format!("plan-narration-{index}")),
                        )
                    })),
            );
        body = body.child(narration);
        for (_, question) in entry.question_targets() {
            body = body.child(question::render(g, question, window, cx));
        }
        for (target, file) in entry.file_targets() {
            body = body.child(
                measure()
                    .pt(px(FILE_GAP))
                    .child(diff::file(file, target, state, t, cx)),
            );
        }
    }
    let viewport = div()
        .id("plan-document")
        .role(Role::Document)
        .aria_label(plan.name)
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .pb(px(40. + bottom_inset))
        .px(relative(0.045));
    let body = body
        .render_with_viewport(viewport, t, window, cx)
        .flex_1()
        .min_h_0()
        .debug_selector(|| "plan-scroll".into());
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(t.background)
        .text_color(t.foreground)
        .ui_text()
        .child(body)
        .into_any_element()
}

const OUTLINE: &str = "Plan outline";

fn outline_toggle(
    open: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    let label = if open {
        "Hide plan outline"
    } else {
        "Show plan outline"
    };
    let button = Button::icon_action(
        "toggle-outline",
        label,
        window_layout::panel_icon(window_layout::RIGHT, 15., t),
    )
    .size(ButtonSize::IconExtraSmall)
    .aria_label(label)
    .on_click(cx.listener(move |g, _, _, cx| {
        g.set_expanded(OUTLINE, !open);
        cx.notify();
    }))
    .render(t)
    .aria_expanded(open)
    .debug_selector(|| "toggle-plan-outline".into());
    Tooltip::new("plan-outline-tip", button, label)
        .placement(Placement::new(OverlaySide::Left))
        .render(t, window, cx)
}

// The workspace already supplies its own resizable inspector and sidebar toggle.
pub fn standalone(plan: Plan, cx: &Context<WorkspaceScreen>) -> AnyElement {
    let root = cx.entity();
    container_query(move |size, window, cx| {
        root.update(cx, |g, cx| {
            let t = g.theme;
            let overlay = size.width < px(700.);
            let open = g.expanded(OUTLINE, !overlay);
            let page = render(g, plan, 0., window, cx);
            div()
                .size_full()
                .relative()
                .flex()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_hidden()
                        .child(page),
                )
                .when(open, |s| {
                    let sidebar = outline(g, plan, overlay, window, cx);
                    s.child(
                        div()
                            .id("standalone-outline")
                            .flex_none()
                            .w(px(266.).min(size.width - px(36.)))
                            .h_full()
                            .border_l_1()
                            .border_color(t.border)
                            .when(overlay, |s| {
                                s.absolute()
                                    .right_0()
                                    .top_0()
                                    .occlude()
                                    .shadow(t.shadow_lg())
                                    .on_mouse_down_out(cx.listener(|g, _, _, cx| {
                                        g.set_expanded(OUTLINE, false);
                                        cx.notify();
                                    }))
                            })
                            .child(sidebar),
                    )
                })
                .when(!open, |s| {
                    s.child(
                        div()
                            .absolute()
                            .right(px(12.))
                            .bottom(px(12.))
                            .rounded(px(Theme::RADIUS_MD))
                            .bg(t.background)
                            .shadow(vec![t.surface_ring()])
                            .child(outline_toggle(false, t, window, cx)),
                    )
                })
        })
    })
    .into_any_element()
}

pub(crate) fn outline(
    g: &WorkspaceScreen,
    plan: Plan,
    overlay: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let state = &g.session().plan;
    let current = state.current();
    let entries = state.entries(plan);
    let active = entries.iter().position(|entry| entry.contains(current));
    let changed = state.highlighted.replace(active) != active;
    if changed && let Some(index) = active {
        state.outline.scroll_to_item(index);
    }
    // Keep the list's identity across jumps so a pending click keeps its target.
    let key = format!(
        "plan-links-{}-{overlay}-{}-{}",
        plan.name,
        t.dark,
        state.open_questions(plan)
    );
    let root = cx.entity();
    let list = window.use_keyed_state(SharedString::from(key), cx, |_, _| OutlineList {
        root,
        plan,
        overlay,
    });
    div()
        .id("plan-outline")
        .role(Role::Navigation)
        .aria_label(OUTLINE)
        .debug_selector(|| "plan-outline".into())
        .size_full()
        .flex()
        .flex_col()
        .bg(t.sidebar)
        .px(px(6.))
        .py(px(8.))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(2.))
                .pl(px(6.))
                .pb(px(6.))
                .meta_text()
                .text_color(t.muted_foreground)
                .child(div().flex_1().child("In this plan"))
                .child(diff_toggle(g, plan, window, cx))
                .when(g.standalone(), |s| {
                    s.child(outline_toggle(true, t, window, cx))
                }),
        )
        // GPUI replays the cached pixels and mouse handlers without rebuilding accessibility nodes.
        .child(
            div()
                .flex_1()
                .min_h_0()
                .child(if changed || window.is_a11y_active() {
                    list.into_any_element()
                } else {
                    list.cached(StyleRefinement::default().size_full())
                        .into_any_element()
                }),
        )
        .into_any_element()
}

struct OutlineList {
    root: Entity<WorkspaceScreen>,
    plan: Plan,
    overlay: bool,
}

impl Render for OutlineList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let overlay = self.overlay;
        self.root.update(cx, |g, cx| {
            let t = g.theme;
            let state = &g.session().plan;
            let active = state.highlighted.get();
            let entries = state.entries(self.plan);
            let sections = entries.iter().enumerate().map(|(index, entry)| {
                let target = entry.target;
                let files = entry.file_targets();
                column()
                    .mb(px(6.))
                    .child(
                        Item::new(entry.title.clone())
                            .size(ItemSize::Compact)
                            .render_selectable(("jump", index), active == Some(index), t)
                            .h(px(25.))
                            .meta_text()
                            .debug_selector(move || format!("plan-jump-{index}"))
                            .on_click(cx.listener(move |g, _, _, cx| {
                                if overlay {
                                    g.set_expanded(OUTLINE, false);
                                }
                                jump(g, target, cx);
                            })),
                    )
                    .children(entry.question_targets().map(|(target, question)| {
                        let answered = state.answer(question.id).is_some();
                        let (icon, tint, status) = question::indicator(answered, t);
                        Item::compact(question.topic, icon, tint)
                            .render_selectable(("jump-question".into(), question.id), false, t)
                            .pl(px(19.))
                            .meta_text()
                            .text_color(if answered {
                                t.muted_foreground
                            } else {
                                t.blue()
                            })
                            .aria_label(question.text)
                            .aria_description(status)
                            .debug_selector(move || format!("plan-jump-question-{}", question.id))
                            .on_click(cx.listener(move |g, _, _, cx| {
                                if overlay {
                                    g.set_expanded(OUTLINE, false);
                                }
                                jump(g, target, cx);
                            }))
                    }))
                    .children(files.map(|(target, file)| {
                        let path = file.path;
                        let icon = if path.ends_with(".md") {
                            Icon::FileText
                        } else {
                            Icon::Code
                        };
                        Item::compact(file_name(path), icon, t.muted_foreground)
                            .action(diff::counts(file.added, file.removed, t))
                            .render_selectable(path, false, t)
                            .pl(px(19.))
                            .meta_text()
                            .text_color(t.muted_foreground)
                            .aria_label(path)
                            .debug_selector(move || format!("plan-jump-{path}"))
                            .on_click(cx.listener(move |g, _, _, cx| {
                                if overlay {
                                    g.set_expanded(OUTLINE, false);
                                }
                                g.session_mut().plan.collapsed.remove(path);
                                jump(g, target, cx);
                            }))
                    }))
            });
            ScrollArea::new("plan-outline-scroll", &state.outline)
                .auto_hide(true)
                .children(sections)
                .render(t, window, cx)
                .size_full()
                .debug_selector(|| "plan-outline-list".into())
        })
    }
}
