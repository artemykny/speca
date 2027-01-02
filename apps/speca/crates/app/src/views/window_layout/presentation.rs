use super::{Activity, LEFT, RIGHT, entity_search};
use components::{Button, Icon, OverlaySide, Placement, Resizable, Tabs, Theme, Tooltip, UiText};
use gpui::{
    AnyElement, App, Div, Pixels, Role, SharedString, Stateful, Transformation, Window,
    container_query, div, prelude::*, px, radians, rgb,
};
use std::{ops::Range, rc::Rc};

const MIN_LEFT: f32 = 184.;
const MIN_RIGHT: f32 = 220.;
const MIN_WORKSPACE: f32 = 320.;
pub const ACTIVITY_BAR_WIDTH: f32 = 36.;

#[derive(Clone, Copy)]
pub(super) enum Action {
    Activity(Activity, bool),
    Panel(&'static str, bool),
    Back,
    Forward,
    AddTab,
    SelectTab(usize),
    CloseTab(usize),
}

type Listener = dyn Fn(&Action, &mut Window, &mut App);

#[derive(Default, Clone)]
pub(super) struct Actions(Option<Rc<Listener>>);

impl Actions {
    pub(super) fn new(listener: impl Fn(&Action, &mut Window, &mut App) + 'static) -> Self {
        Self(Some(Rc::new(listener)))
    }

    fn button(&self, button: Button, action: Action) -> Button {
        if let Some(listener) = self.0.clone() {
            button.on_click(move |_, window, cx| listener(&action, window, cx))
        } else {
            button
        }
    }

    fn activity_bar(
        &self,
        selected: Option<Activity>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        div()
            .id("activity-bar")
            .debug_selector(|| "layout-activity-bar".into())
            .role(Role::Navigation)
            .aria_label("Activity bar")
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .w(px(ACTIVITY_BAR_WIDTH))
            .pt(px(5.))
            .gap(px(5.))
            .border_r_1()
            .border_color(t.border.opacity(0.6))
            .children(Activity::ALL.into_iter().map(|activity| {
                let name = activity.name();
                let active = selected == Some(activity);
                let color = if active {
                    t.foreground
                } else {
                    t.muted_foreground
                };
                let button = Button::icon_action(name, name, activity.icon().render(16., color));
                let item = self
                    .button(button, Action::Activity(activity, !active))
                    .render(t)
                    .debug_selector(move || format!("activity-{name}"))
                    .aria_expanded(active)
                    .size(px(26.))
                    .when(active, |s| s.bg(t.accent));
                let hint = if activity == Activity::Search {
                    entity_search::SIDEBAR_HINT
                } else {
                    name
                };
                Tooltip::new(name, item, hint)
                    .placement(Placement::new(OverlaySide::Right))
                    .render(t, window, cx)
            }))
    }

    fn panel_toggle(
        &self,
        label: &'static str,
        open: bool,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let icon = Icon::PanelLeft
            .render(16., t.muted_foreground)
            .when(label == RIGHT, |s| {
                s.with_transformation(Transformation::rotate(radians(std::f32::consts::PI)))
            });
        let button = Button::icon_action(label, label, icon);
        let button = self
            .button(button, Action::Panel(label, !open))
            .render(t)
            .debug_selector(move || format!("toggle-{label}"))
            .aria_expanded(open);
        let verb = if open { "Hide" } else { "Show" };
        let panel = label.to_lowercase();
        Tooltip::new(label, button, format!("{verb} {panel}"))
            .placement(Placement::new(OverlaySide::Bottom))
            .render(t, window, cx)
    }
}

pub fn activity_bar(
    selected: Option<Activity>,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    Actions::default().activity_bar(selected, t, window, cx)
}

fn header(t: Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(38.))
        .px(px(8.))
        .pt(px(1.))
        .border_b_1()
        .border_color(t.border.opacity(0.6))
}

#[derive(Default)]
pub struct TabBar {
    /// Label, icon and unsaved marker in display order.
    pub entries: Vec<(SharedString, Icon, bool)>,
    pub selected: Option<usize>,
    pub read_only_branch: Option<SharedString>,
}

impl TabBar {
    pub fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Div {
        self.add_to(header(t).gap(px(6.)), &Actions::default(), t, window, cx)
    }

    fn add_to(
        self,
        title: Div,
        actions: &Actions,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let status = self.read_only_branch.as_ref().map(|branch| {
            let status = div()
                .id("branch-status")
                .debug_selector(|| "branch-inspection".into())
                .role(Role::Status)
                .aria_label(format!("{branch} · Read-only"))
                .flex()
                .items_center()
                .justify_center()
                .size(px(28.))
                .child(Icon::Lock.render(15., t.muted_foreground));
            Tooltip::new("branch-status-tip", status, "This branch is read-only.")
                .placement(Placement::new(OverlaySide::Bottom))
                .render(t, window, cx)
                .flex_none()
        });
        title
            .child(self.documents(actions.clone(), t))
            .children(status)
    }

    fn documents(self, actions: Actions, t: Theme) -> impl IntoElement {
        container_query(move |size, _, _| {
            const ADD_SPACE: f32 = 36.;
            const GAP: f32 = 3.;
            let available = f32::from(size.width);
            let add = Button::icon_action(
                "new-tab",
                "New tab",
                Icon::Plus.render(16., t.muted_foreground),
            );
            div()
                .flex()
                .h_full()
                .items_center()
                .min_w_0()
                .gap(px(GAP))
                .debug_selector(|| "layout-tabs".into())
                .when_some(self.selected, |s, selected| {
                    let close = actions.0.clone();
                    let mut tabs = Tabs::documents(
                        "documents",
                        self.entries,
                        selected,
                        available - ADD_SPACE - GAP,
                        move |index, window, cx| {
                            if let Some(listener) = &close {
                                listener(&Action::CloseTab(*index), window, cx);
                            }
                        },
                    );
                    if let Some(listener) = actions.0.clone() {
                        tabs = tabs.on_select(move |index, window, cx| {
                            listener(&Action::SelectTab(*index), window, cx)
                        });
                    }
                    s.child(tabs.render(t).aria_label("Open tabs"))
                })
                .child(
                    actions
                        .button(add, Action::AddTab)
                        .render(t)
                        .debug_selector(|| "new-tab".into())
                        .rounded_full(),
                )
        })
        .flex_1()
        .min_w_0()
    }
}

#[derive(Clone, Copy)]
pub enum Resize {
    Left(f32),
    Right(f32),
}

/// The window owns its chrome and the bounds of its three content slots.
pub struct WindowLayout {
    pub sidebar: Option<(Activity, AnyElement)>,
    pub document: AnyElement,
    pub inspector: Option<AnyElement>,
    pub tabs: TabBar,
    pub left_width: Option<f32>,
    pub right_width: Option<f32>,
    pub supports_inspector: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub(super) actions: Actions,
}

impl WindowLayout {
    pub fn new(document: AnyElement, tabs: TabBar) -> Self {
        Self {
            sidebar: None,
            document,
            inspector: None,
            tabs,
            left_width: None,
            right_width: None,
            supports_inspector: true,
            can_go_back: false,
            can_go_forward: false,
            actions: Actions::default(),
        }
    }

    pub(crate) fn compact(width: f32) -> bool {
        width < MIN_LEFT + MIN_WORKSPACE + MIN_RIGHT
    }

    pub(crate) fn allows_inspector(&self, width: f32) -> bool {
        self.supports_inspector && !(Self::compact(width) && self.sidebar.is_some())
    }

    // The macOS window buttons sit one point above the toolbar icons.
    fn window_controls(&self, toggle: Stateful<Div>, narrow: bool, t: Theme) -> Div {
        let mut controls = div()
            .flex()
            .flex_none()
            .items_center()
            .when(cfg!(target_os = "macos") && !narrow, |s| {
                s.child(
                    div()
                        .debug_selector(|| "window-buttons".into())
                        .flex()
                        .flex_none()
                        .ml(px(8.))
                        .mr(px(14.))
                        .mb(px(2.))
                        .gap(px(9.))
                        .children(
                            [0xff6058, 0xffbd44, 0x28c840]
                                .map(|color| div().size(px(14.)).rounded_full().bg(rgb(color))),
                        ),
                )
            })
            .child(toggle)
            .when(self.sidebar.is_some(), |s| s.flex_1().child(div().flex_1()));
        if !narrow {
            for (name, icon, action, enabled) in [
                ("Back", Icon::ChevronLeft, Action::Back, self.can_go_back),
                (
                    "Forward",
                    Icon::ChevronRight,
                    Action::Forward,
                    self.can_go_forward,
                ),
            ] {
                let arrow = Button::icon_action(name, name, icon.render(14., t.muted_foreground))
                    .disabled(!enabled);
                controls = controls.child(if enabled {
                    self.actions
                        .button(arrow, action)
                        .render(t)
                        .debug_selector(move || name.into())
                } else {
                    arrow.render(t).opacity(0.35)
                });
            }
        }
        controls
    }

    /// Return the document's horizontal bounds for overlays spanning the window.
    pub fn render(
        self,
        width: f32,
        t: Theme,
        on_resize: impl Fn(&Resize, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> (Div, Range<Pixels>) {
        let width = width.max(1.);
        let compact = Self::compact(width);
        let left_open = self.sidebar.is_some();
        let right_open = self.inspector.is_some() && self.allows_inspector(width);
        let center_min = if compact { 256. } else { MIN_WORKSPACE };
        let left = if left_open {
            let limit = width - center_min - if right_open { MIN_RIGHT } else { 0. };
            self.left_width
                .unwrap_or(272.)
                .max(MIN_LEFT)
                .min(limit.max(0.))
        } else {
            0.
        };
        let remaining = width - left;
        let right = if right_open {
            let initial = self
                .right_width
                .unwrap_or_else(|| (width * 0.26).round().min(432.));
            initial.max(MIN_RIGHT).min((remaining - center_min).max(0.))
        } else {
            0.
        };
        let actions = &self.actions;
        let left_toggle = actions.panel_toggle(LEFT, left_open, t, window, cx);
        let controls = self.window_controls(left_toggle, remaining - right < 380. && !left_open, t);
        let mut title = header(t).gap(px(6.));
        // Keep the bar under the window controls whichever pane holds them.
        let activity = self.sidebar.as_ref().map(|(activity, _)| *activity);
        let with_bar = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(actions.activity_bar(activity, t, window, cx));
        let document = slot(self.document);
        let (left_panel, document) = if let Some((_, content)) = self.sidebar {
            let panel = with_bar.child(slot(content));
            (
                Some(sidebar(LEFT, header(t).child(controls), panel)),
                document,
            )
        } else {
            title = title.child(controls);
            (None, with_bar.child(document))
        };
        title = self.tabs.add_to(title, actions, t, window, cx);
        let right_panel = if let Some(content) = self.inspector.filter(|_| right_open) {
            let toggle = actions.panel_toggle(RIGHT, true, t, window, cx);
            Some(sidebar(
                RIGHT,
                header(t).justify_end().child(toggle),
                slot(content),
            ))
        } else {
            if self.supports_inspector {
                title = title.child(actions.panel_toggle(RIGHT, false, t, window, cx));
            }
            None
        };
        let mut body = column().child(title).child(document).into_any_element();
        let rule = Theme {
            border: t.border.opacity(0.6),
            ..t
        };
        let on_resize = Rc::new(on_resize);
        if let Some(panel) = right_panel {
            let resized = on_resize.clone();
            body = Resizable::new("right-split", 1. - right / remaining, body, panel)
                .minimums(center_min / remaining, MIN_RIGHT / remaining)
                .on_resize(move |fraction, window, cx| {
                    resized(
                        &Resize::Right(((1. - fraction) * remaining).round()),
                        window,
                        cx,
                    )
                })
                .render(rule, window, cx)
                .size_full()
                .into_any_element();
        }
        if let Some(panel) = left_panel {
            body = Resizable::new("left-split", left / width, panel, body)
                .minimums(MIN_LEFT / width, (center_min + right) / width)
                .on_resize(move |fraction, window, cx| {
                    on_resize(&Resize::Left((fraction * width).round()), window, cx)
                })
                .render(rule, window, cx)
                .size_full()
                .into_any_element();
        }
        let start = if left_open { left } else { ACTIVITY_BAR_WIDTH };
        (
            column()
                .bg(t.background)
                .text_color(t.foreground)
                .ui_text()
                .child(body),
            px(start)..px(width - right),
        )
    }
}

fn column() -> Div {
    div().size_full().flex().flex_col()
}

fn slot(content: AnyElement) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .child(content)
}

fn sidebar(label: &'static str, header: Div, content: Div) -> Div {
    column()
        .debug_selector(move || format!("pane-{label}"))
        .child(header)
        .child(content)
}
