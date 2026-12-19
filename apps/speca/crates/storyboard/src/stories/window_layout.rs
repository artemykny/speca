use super::left_sidebar::{ACTIVITIES, PRODUCT_ENTITIES, file_name};
use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{
    Button, Empty, Icon, OverlaySide, Placement, Resizable, Tabs, Theme, Tooltip, UiText,
};
use gpui::{
    AnyElement, Context, Div, Pixels, Role, SharedString, Size, Stateful, Transformation, Window,
    container_query, div, prelude::*, px, radians, rgb,
};

pub(super) const STORY: Story = Story::page(
    Section::Patterns,
    "Window layout",
    Icon::Grid,
    "Switch views in the activity bar, resize sidebars or open and close tabs.",
    render,
)
.cases(&["Sidebars open", "Sidebars closed"]);

const MIN_LEFT: f32 = 184.;
const MIN_RIGHT: f32 = 220.;
const MIN_WORKSPACE: f32 = 320.;
const ACTIVITY_BAR_WIDTH: f32 = 36.;
const LEFT: &str = "Left sidebar";
const RIGHT: &str = "Right sidebar";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    File(&'static str),
    Untitled(usize),
    Agent,
}

impl Tab {
    fn name(self) -> SharedString {
        match self {
            Self::File(path) => file_name(path).into(),
            Self::Untitled(id) => format!("Untitled {id}").into(),
            Self::Agent => "Agent".into(),
        }
    }
}

#[derive(Default)]
struct Navigation {
    tabs: Vec<Tab>,
    history: Vec<Tab>,
    position: usize,
    next_id: usize,
}

impl Navigation {
    fn new(paths: &[&'static str]) -> Self {
        Self {
            tabs: paths.iter().copied().map(Tab::File).collect(),
            history: paths.first().copied().map(Tab::File).into_iter().collect(),
            ..Self::default()
        }
    }

    fn current(&self) -> Option<Tab> {
        self.history.get(self.position).copied()
    }

    fn path(&self) -> Option<&'static str> {
        match self.current()? {
            Tab::File(path) => Some(path),
            Tab::Untitled(_) => None,
            // The agent keeps the workspace selection and inspector in context.
            Tab::Agent => self.history[..self.position]
                .iter()
                .rev()
                .find_map(|tab| match tab {
                    Tab::File(path) => Some(*path),
                    _ => None,
                }),
        }
    }

    fn visit(&mut self, tab: Tab) {
        if !self.tabs.contains(&tab) {
            self.tabs.push(tab);
        }
        if self.current() != Some(tab) {
            self.history.truncate(self.position + 1);
            self.position = self.history.len();
            self.history.push(tab);
        }
    }

    fn add(&mut self) {
        self.next_id += 1;
        self.visit(Tab::Untitled(self.next_id));
    }

    fn close(&mut self, index: usize) {
        let id = self.tabs.remove(index);
        // Removing the agent from history restores the prior document, or
        // the next visit when the agent was the first entry.
        let restore_visit = id == Tab::Agent && self.history.len() > 1;
        if self.current() == Some(id)
            && !restore_visit
            && let Some(&next) = self.tabs.get(index).or_else(|| self.tabs.last())
        {
            self.visit(next);
        }
        // Removing a tab can leave two visits to the same tab next to each other.
        let mut history = Vec::new();
        for (i, &entry) in self.history.iter().enumerate() {
            if entry != id && history.last() != Some(&entry) {
                history.push(entry);
            }
            if i == self.position {
                self.position = history.len().saturating_sub(1);
            }
        }
        self.history = history;
    }
}

fn navigate(g: &Gallery, cx: &mut Context<Gallery>, change: impl FnOnce(&mut Navigation)) {
    g.story
        .state::<Navigation>(cx)
        .update(cx, |nav, _| change(nav));
    cx.notify();
}

pub(super) fn clear_tabs(g: &Gallery, branch: usize, cx: &mut Context<Gallery>) {
    if let Some(nav) = g.story.existing_state::<Navigation>(branch) {
        nav.update(cx, |nav, _| *nav = Navigation::default());
        cx.notify();
    }
}

pub(super) fn active_path(g: &Gallery, cx: &mut Context<Gallery>) -> Option<&'static str> {
    g.story.state::<Navigation>(cx).read(cx).path()
}

pub(super) fn agent_is_tab(g: &Gallery, cx: &mut Context<Gallery>) -> bool {
    g.story
        .existing_state::<Navigation>(g.story.scope())
        .is_some_and(|nav| nav.read(cx).tabs.contains(&Tab::Agent))
}

pub(super) fn agent_is_current(g: &Gallery, cx: &mut Context<Gallery>) -> bool {
    g.story
        .existing_state::<Navigation>(g.story.scope())
        .is_some_and(|nav| nav.read(cx).current() == Some(Tab::Agent))
}

pub(super) fn open_agent(g: &mut Gallery, cx: &mut Context<Gallery>) {
    navigate(g, cx, |nav| nav.visit(Tab::Agent));
}

pub(super) fn dock_agent(g: &mut Gallery, cx: &mut Context<Gallery>) {
    navigate(g, cx, |nav| {
        if let Some(index) = nav.tabs.iter().position(|tab| *tab == Tab::Agent) {
            nav.close(index);
        }
    });
}

pub(super) fn open_file(g: &mut Gallery, path: &'static str, cx: &mut Context<Gallery>) {
    navigate(g, cx, |nav| {
        let untitled = nav.current().filter(|tab| matches!(tab, Tab::Untitled(_)));
        nav.visit(Tab::File(path));
        if let Some(index) = untitled.and_then(|tab| nav.tabs.iter().position(|&item| item == tab))
        {
            nav.close(index);
        }
    });
    g.story.log(format!("Opened {path}"));
}

fn column() -> Div {
    div().size_full().flex().flex_col()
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

fn set_panel(g: &mut Gallery, label: &'static str, open: bool, compact: bool) {
    g.story.set(label, open.into());
    if compact {
        g.story.set(if label == RIGHT { LEFT } else { RIGHT }, 0);
    }
}

fn activity_bar(
    selected: Option<usize>,
    compact: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> impl IntoElement {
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
        .children(
            ACTIVITIES
                .into_iter()
                .enumerate()
                .map(|(index, (name, icon))| {
                    let active = selected == Some(index);
                    let color = if active {
                        t.foreground
                    } else {
                        t.muted_foreground
                    };
                    let item = Button::icon_action(name, name, icon.render(16., color))
                        .on_click(cx.listener(move |g, _, _, cx| {
                            g.story.set("activity", index);
                            set_panel(g, LEFT, !active, compact);
                            cx.notify();
                        }))
                        .render(t)
                        .debug_selector(move || format!("activity-{name}"))
                        .aria_expanded(active)
                        .size(px(26.))
                        .when(active, |s| s.bg(t.accent));
                    Tooltip::new(name, item, name)
                        .placement(Placement::new(OverlaySide::Right))
                        .render(t, window, cx)
                }),
        )
}

fn panel_toggle(
    label: &'static str,
    open: bool,
    compact: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let button = Button::icon_action(label, label, panel_icon(label, 16., t))
        .on_click(cx.listener(move |g, _, _, cx| {
            set_panel(g, label, !open, compact);
            cx.notify();
        }))
        .render(t)
        .debug_selector(move || format!("toggle-{label}"))
        .aria_expanded(open);
    let verb = if open { "Hide" } else { "Show" };
    let panel = label.to_lowercase();
    Tooltip::new(label, button, format!("{verb} {panel}"))
        .placement(Placement::new(OverlaySide::Bottom))
        .render(t, window, cx)
}

// The macOS window buttons sit one point above the toolbar icons.
fn window_controls(
    toggle: Stateful<Div>,
    nav: &Navigation,
    collapsed: bool,
    narrow: bool,
    t: Theme,
    cx: &Context<Gallery>,
) -> Div {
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
        .when(!collapsed, |s| s.flex_1().child(div().flex_1()));
    if !narrow {
        for (name, icon, destination) in [
            ("Back", Icon::ChevronLeft, nav.position.checked_sub(1)),
            (
                "Forward",
                Icon::ChevronRight,
                (nav.position + 1 < nav.history.len()).then_some(nav.position + 1),
            ),
        ] {
            let arrow = Button::icon_action(name, name, icon.render(14., t.muted_foreground))
                .disabled(destination.is_none());
            controls = controls.child(if let Some(index) = destination {
                arrow
                    .on_click(cx.listener(move |g, _, _, cx| {
                        navigate(g, cx, |nav| nav.position = index);
                    }))
                    .render(t)
                    .debug_selector(move || name.into())
            } else {
                arrow.render(t).opacity(0.35)
            });
        }
    }
    controls
}

fn tab_strip(
    tabs: &[Tab],
    current: Option<Tab>,
    available: f32,
    t: Theme,
    cx: &Context<Gallery>,
) -> Div {
    const ADD_SPACE: f32 = 36.;
    const GAP: f32 = 3.;
    let add = Button::icon_action(
        "new-tab",
        "New tab",
        Icon::Plus.render(16., t.muted_foreground),
    )
    .on_click(cx.listener(|g, _, _, cx| navigate(g, cx, Navigation::add)))
    .render(t)
    .debug_selector(|| "new-tab".into())
    .rounded_full();
    div()
        .flex()
        .h_full()
        .items_center()
        .min_w_0()
        .gap(px(GAP))
        .debug_selector(|| "layout-tabs".into())
        .when_some(
            tabs.iter().position(|&id| Some(id) == current),
            |s, selected| {
                let documents = tabs.iter().map(|&id| {
                    let icon = match id {
                        Tab::File(path) if path.ends_with('/') => Icon::Folder,
                        Tab::Agent => Icon::Chat,
                        _ => Icon::FileText,
                    };
                    (id.name(), icon)
                });
                s.child(
                    Tabs::documents(
                        "documents",
                        documents,
                        selected,
                        available - ADD_SPACE - GAP,
                        cx.listener(|g, index: &usize, _, cx| {
                            navigate(g, cx, |nav| nav.close(*index))
                        }),
                    )
                    .on_select(cx.listener(|g, index: &usize, _, cx| {
                        navigate(g, cx, |nav| nav.visit(nav.tabs[*index]))
                    }))
                    .render(t)
                    .aria_label("Open tabs"),
                )
            },
        )
        .child(add)
}

fn panel_icon(label: &str, size: f32, t: Theme) -> gpui::Svg {
    Icon::PanelLeft
        .render(size, t.muted_foreground)
        .when(label == RIGHT, |s| {
            s.with_transformation(Transformation::rotate(radians(std::f32::consts::PI)))
        })
}

fn region(label: SharedString, icon: gpui::Svg, t: Theme) -> impl IntoElement {
    container_query(move |size, _, _| {
        Empty::new(label.clone())
            .compact(true)
            .media(icon)
            .description(format!(
                "{:.0} × {:.0}",
                f32::from(size.width),
                f32::from(size.height)
            ))
            .render(t)
            .size_full()
            .id(label.clone())
            .debug_selector(move || label.to_string())
    })
    .flex_1()
    .min_h_0()
    .min_w_0()
}

fn sidebar(label: &'static str, header: Div, content: impl IntoElement) -> Div {
    column()
        .debug_selector(move || format!("pane-{label}"))
        .child(header)
        .child(content)
}

pub(super) enum Pane {
    Left {
        name: &'static str,
        icon: Icon,
        path: Option<&'static str>,
    },
    Center(Page),
    Right(Option<&'static str>),
}

pub(super) enum Page {
    Entity(&'static str),
    Placeholder(AnyElement),
    Agent,
}

// Position floating windows relative to the document, above all three panes.
type RenderOverlay = fn(
    &Gallery,
    Size<Pixels>,
    std::ops::Range<Pixels>,
    &mut Context<Gallery>,
) -> Option<AnyElement>;

type RenderPane = fn(&Gallery, Pane, &mut Window, &mut Context<Gallery>) -> AnyElement;

fn render(g: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    render_with(
        g,
        PRODUCT_ENTITIES,
        None,
        |g, pane, _, _| {
            let t = g.theme;
            match pane {
                Pane::Left { name, icon, .. } => {
                    region(name.into(), icon.render(24., t.muted_foreground), t)
                }
                Pane::Center(Page::Placeholder(placeholder)) => return placeholder,
                Pane::Center(Page::Agent) => region(
                    Tab::Agent.name(),
                    Icon::Chat.render(24., t.muted_foreground),
                    t,
                ),
                Pane::Center(Page::Entity(path)) => region(
                    file_name(path).into(),
                    Icon::FileText.render(24., t.muted_foreground),
                    t,
                ),
                Pane::Right(_) => region(RIGHT.into(), panel_icon(RIGHT, 24., t), t),
            }
            .into_any_element()
        },
        None,
        cx,
    )
}

pub(super) fn render_with(
    g: &Gallery,
    paths: &[&'static str],
    left_width: Option<f32>,
    render_pane: RenderPane,
    overlay: Option<RenderOverlay>,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    g.story.state_with(cx, || Navigation::new(paths));
    let gallery = cx.entity();
    container_query(move |size, window, cx| {
        gallery.update(cx, |g, cx| {
            let (body, document) =
                layout(g, size.width.into(), left_width, render_pane, window, cx);
            body.relative()
                .children(overlay.and_then(|render| render(g, size, document, cx)))
        })
    })
    .into_any_element()
}

fn layout(
    g: &Gallery,
    width: f32,
    left_width: Option<f32>,
    render_pane: RenderPane,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> (Div, std::ops::Range<Pixels>) {
    let t = g.theme;
    let compact = width < MIN_LEFT + MIN_WORKSPACE + MIN_RIGHT;
    let initial = usize::from(g.story.case == 0);
    let left_open = g.story.value_or(LEFT, initial) != 0;
    let right_open = g.story.value_or(RIGHT, initial) != 0 && !(compact && left_open);
    let center_min = if compact { 256. } else { MIN_WORKSPACE };
    let left = if left_open {
        let limit = width - center_min - if right_open { MIN_RIGHT } else { 0. };
        let initial = left_width.unwrap_or_else(|| (width * 0.2).round().min(232.));
        (g.story.value_or("left", initial as usize) as f32)
            .max(MIN_LEFT)
            .min(limit)
    } else {
        0.
    };
    let remaining = width - left;
    let right = if right_open {
        let initial = (width * 0.26).round().min(432.);
        (g.story.value_or("right", initial as usize) as f32)
            .max(MIN_RIGHT)
            .min(remaining - center_min)
    } else {
        0.
    };
    let center = remaining - right;
    let left_toggle = panel_toggle(LEFT, left_open, compact, t, window, cx);
    let right_toggle = panel_toggle(RIGHT, right_open, compact, t, window, cx);
    let state = g.story.state::<Navigation>(cx);
    let pages = state.read(cx);
    let current = pages.current();
    let tabs = pages.tabs.clone();
    let controls = window_controls(
        left_toggle,
        pages,
        !left_open,
        center < 380. && !left_open,
        t,
        cx,
    );
    let mut title = header(t).gap(px(6.));
    let path = pages.path();
    let page = match current {
        Some(Tab::File(path)) => Page::Entity(path),
        Some(Tab::Agent) => Page::Agent,
        Some(Tab::Untitled(_)) | None => Page::Placeholder(
            region(
                current
                    .map(Tab::name)
                    .unwrap_or_else(|| "No open tabs".into()),
                Icon::FileText.render(24., t.muted_foreground),
                t,
            )
            .into_any_element(),
        ),
    };
    let document = render_pane(g, Pane::Center(page), window, cx);
    // Keep the bar under the window controls whichever pane holds them.
    let activity = left_open.then(|| g.story.value("activity"));
    let with_bar = div()
        .flex()
        .flex_1()
        .min_h_0()
        .child(activity_bar(activity, compact, t, window, cx));
    let (left_panel, document) = if let Some(index) = activity {
        let (name, icon) = ACTIVITIES[index];
        let panel = with_bar.child(render_pane(g, Pane::Left { name, icon, path }, window, cx));
        (
            Some(sidebar(LEFT, header(t).child(controls), panel)),
            document,
        )
    } else {
        title = title.child(controls);
        (None, with_bar.child(document).into_any_element())
    };
    let gallery = cx.entity();
    title = title.child(
        container_query(move |size, _, cx| {
            gallery.update(cx, |_, cx| {
                tab_strip(&tabs, current, size.width.into(), t, cx)
            })
        })
        .flex_1()
        .min_w_0(),
    );
    let right_panel = if right_open {
        Some(sidebar(
            RIGHT,
            header(t).justify_end().child(right_toggle),
            render_pane(g, Pane::Right(path), window, cx),
        ))
    } else {
        title = title.child(right_toggle);
        None
    };
    let mut body = column().child(title).child(document).into_any_element();
    let rule = Theme {
        border: t.border.opacity(0.6),
        ..t
    };
    if let Some(panel) = right_panel {
        body = Resizable::new("right-split", 1. - right / remaining, body, panel)
            .minimums(center_min / remaining, MIN_RIGHT / remaining)
            .on_resize(cx.listener(move |g, fraction: &f32, _, cx| {
                g.story
                    .set("right", ((1. - fraction) * remaining).round() as usize);
                cx.notify();
            }))
            .render(rule, window, cx)
            .size_full()
            .into_any_element();
    }
    if let Some(panel) = left_panel {
        body = Resizable::new("left-split", left / width, panel, body)
            .minimums(MIN_LEFT / width, (center_min + right) / width)
            .on_resize(cx.listener(move |g, fraction: &f32, _, cx| {
                g.story.set("left", (fraction * width).round() as usize);
                cx.notify();
            }))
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

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, size};

    fn click(cx: &mut VisualTestContext, label: &'static str) {
        let target = cx.debug_bounds(label).unwrap().center();
        cx.simulate_click(target, Modifiers::none());
    }

    #[test]
    fn closing_agent_restores_the_previous_tab_and_preserves_forward_history() {
        let mut nav = Navigation::new(&["Cart", "Checkout", "Orders"]);
        let files = nav.tabs.clone();
        nav.visit(Tab::File("Checkout"));
        nav.visit(Tab::Agent);
        nav.visit(Tab::Agent);
        assert_eq!(nav.tabs.len(), files.len() + 1);
        assert_eq!(nav.history.len(), 3);
        assert_eq!(nav.path(), Some("Checkout"));
        nav.visit(Tab::File("Orders"));
        nav.position -= 1;
        assert_eq!(nav.current(), Some(Tab::Agent));
        nav.close(files.len());
        assert_eq!(nav.tabs, files);
        assert_eq!(nav.current(), Some(Tab::File("Checkout")));
        assert_eq!(nav.history, files);
        nav.position += 1;
        assert_eq!(nav.path(), Some("Orders"));
    }

    #[test]
    fn agent_works_without_a_selected_file() {
        let mut nav = Navigation::default();
        nav.visit(Tab::Agent);
        assert_eq!(nav.path(), None);
        nav.close(0);
        assert_eq!(nav.current(), None);
        nav.add();
        nav.visit(Tab::Agent);
        nav.close(1);
        assert_eq!(nav.current(), Some(Tab::Untitled(1)));
        assert_eq!(nav.path(), None);
    }

    #[cfg(target_os = "macos")]
    #[gpui::test]
    fn window_buttons_stay_in_place_when_the_sidebar_closes(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.run_until_parked();
        let origin = cx.debug_bounds("story-stage").unwrap().origin;
        for _ in 0..2 {
            let lights = cx.debug_bounds("window-buttons").unwrap();
            assert_eq!(lights.origin - origin, point(px(16.), px(11.)));
            assert_eq!(lights.size, size(px(60.), px(14.)));
            let toggle = cx.debug_bounds("toggle-Left sidebar").unwrap();
            assert_eq!(toggle.center() - origin, point(px(104.), px(19.)));
            assert_eq!(
                cx.debug_bounds("new-tab").unwrap().center().y,
                toggle.center().y
            );
            click(cx, "toggle-Left sidebar");
        }
    }

    #[gpui::test]
    fn sidebars_span_the_window_and_restore_their_widths(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.run_until_parked();
        let stage = cx.debug_bounds("story-stage").unwrap();
        for tab in ["tab-Cart", "tab-Checkout", "tab-Orders"] {
            assert_eq!(cx.debug_bounds(tab).unwrap().size, size(px(152.), px(28.)));
        }
        assert_eq!(
            cx.debug_bounds("close-Cart").unwrap().size,
            size(px(20.), px(20.))
        );
        assert_eq!(
            cx.debug_bounds("activity-Workspace").unwrap().size,
            size(px(26.), px(26.))
        );
        assert_eq!(
            cx.debug_bounds("new-tab").unwrap().size,
            size(px(28.), px(28.))
        );
        let bar = cx.debug_bounds("layout-activity-bar").unwrap();
        assert_eq!(bar.left(), stage.left());
        assert_eq!(bar.size.width, px(ACTIVITY_BAR_WIDTH));
        assert_eq!(bar.right(), cx.debug_bounds("Workspace").unwrap().left());
        for name in ["layout-activity-bar", "Workspace", "Cart", RIGHT] {
            let placeholder = cx.debug_bounds(name).unwrap();
            assert_eq!(placeholder.top(), stage.top() + px(38.));
            assert_eq!(placeholder.bottom(), stage.bottom());
        }
        for (toggle, panel, content, other, delta) in [
            (
                "toggle-Left sidebar",
                "pane-Left sidebar",
                "Workspace",
                "pane-Right sidebar",
                48.,
            ),
            (
                "toggle-Right sidebar",
                "pane-Right sidebar",
                RIGHT,
                "pane-Left sidebar",
                -48.,
            ),
        ] {
            let fixed = cx.debug_bounds(other).unwrap();
            let initial = cx.debug_bounds(panel).unwrap();
            let content_width = cx.debug_bounds(content).unwrap().size.width;
            assert_eq!(initial.top(), stage.top());
            assert_eq!(initial.bottom(), stage.bottom());
            let center = cx.debug_bounds("Cart").unwrap();
            let x = if delta > 0. {
                center.left()
            } else {
                center.right()
            };
            let start = point(x, center.center().y);
            let end = start + point(px(delta), px(0.));
            cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
            let resized = cx.debug_bounds(panel).unwrap();
            assert_eq!(resized.size.width, initial.size.width + px(48.));
            click(cx, toggle);
            assert!(cx.debug_bounds(panel).is_none());
            assert_eq!(cx.debug_bounds("layout-activity-bar"), Some(bar));
            assert_eq!(cx.debug_bounds(other), Some(fixed));
            assert_eq!(
                cx.debug_bounds("Cart").unwrap().size.width,
                center.size.width + content_width
            );
            click(cx, toggle);
            assert_eq!(cx.debug_bounds(panel), Some(resized));
        }
    }

    #[gpui::test]
    fn activity_bar_switches_and_restores_views_without_navigating(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.run_until_parked();
        click(cx, "tab-Checkout");
        let sidebar = cx.debug_bounds("Workspace").unwrap();
        let right = cx.debug_bounds(RIGHT).unwrap();
        click(cx, "activity-Plan");
        assert_eq!(cx.debug_bounds("Plan"), Some(sidebar));
        cx.simulate_keystrokes("tab enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert_eq!(cx.debug_bounds("Changes"), Some(sidebar));
        click(cx, "activity-Changes");
        assert!(cx.debug_bounds("pane-Left sidebar").is_none());
        click(cx, "toggle-Left sidebar");
        assert_eq!(cx.debug_bounds("Changes"), Some(sidebar));
        click(cx, "toggle-Left sidebar");
        click(cx, "activity-Commit");
        assert_eq!(cx.debug_bounds("Commit"), Some(sidebar));
        click(cx, "activity-Branches");
        assert_eq!(cx.debug_bounds("Branches"), Some(sidebar));
        assert_eq!(cx.debug_bounds(RIGHT), Some(right));
        assert!(cx.debug_bounds("Checkout").is_some());
        click(cx, "Back");
        assert!(cx.debug_bounds("Cart").is_some());
    }

    #[gpui::test]
    fn navigation_moves_into_the_header_without_losing_tabs(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.run_until_parked();
        click(cx, "tab-Checkout");
        click(cx, "Back");
        assert!(cx.debug_bounds("Cart").is_some());
        click(cx, "Forward");
        click(cx, "toggle-Left sidebar");
        click(cx, "toggle-Right sidebar");
        assert!(cx.debug_bounds("pane-Left sidebar").is_none());
        assert!(cx.debug_bounds("pane-Right sidebar").is_none());
        let tabs = cx.debug_bounds("layout-tabs").unwrap();
        assert!(cx.debug_bounds("toggle-Left sidebar").unwrap().right() <= tabs.left());
        assert!(
            cx.debug_bounds("new-tab").unwrap().right()
                <= cx.debug_bounds("toggle-Right sidebar").unwrap().left()
        );
        let document = cx.debug_bounds("Checkout").unwrap();
        assert_eq!(
            document.left(),
            cx.debug_bounds("layout-activity-bar").unwrap().right()
        );
        assert_eq!(
            document.right(),
            cx.debug_bounds("story-stage").unwrap().right()
        );
        click(cx, "new-tab");
        assert!(cx.debug_bounds("Untitled 1").is_some());
        click(cx, "toggle-Left sidebar");
        click(cx, "tab-Orders");
        assert!(cx.debug_bounds("Orders").is_some());
    }

    #[gpui::test]
    fn closing_tabs_keeps_selection_and_history_valid(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.run_until_parked();

        click(cx, "tab-Cart");
        cx.simulate_keystrokes("left");
        assert!(cx.debug_bounds("Cart").is_some());
        cx.simulate_keystrokes("right right right");
        assert!(cx.debug_bounds("Orders").is_some());
        cx.simulate_keystrokes("left");
        click(cx, "close-Cart");
        assert!(cx.debug_bounds("Checkout").is_some());
        assert!(cx.debug_bounds("tab-Cart").is_none());
        click(cx, "new-tab");
        click(cx, "tab-Orders");
        click(cx, "close-Orders");
        assert!(cx.debug_bounds("Untitled 1").is_some());
        click(cx, "Back");
        assert!(cx.debug_bounds("Checkout").is_some());
        assert!(cx.debug_bounds("Back").is_none());
        click(cx, "Forward");
        click(cx, "close-Untitled 1");
        assert!(cx.debug_bounds("Checkout").is_some());
        click(cx, "close-Checkout");
        assert!(cx.debug_bounds("No open tabs").is_some());
        click(cx, "new-tab");
        assert!(cx.debug_bounds("Untitled 2").is_some());
        assert!(cx.debug_bounds("Back").is_none());
    }

    #[gpui::test]
    fn narrow_preview_keeps_both_toggles_and_the_tab_picker_accessible(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
        cx.simulate_keystrokes("escape");
        cx.simulate_resize(size(px(820.), px(600.)));
        gallery.update(cx, |g, cx| {
            g.story.set("right", 400);
            cx.notify();
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("pane-Left sidebar").is_some());
        assert!(cx.debug_bounds("pane-Right sidebar").is_none());
        click(cx, "new-tab");
        assert!(cx.debug_bounds("Untitled 1").is_some());
        click(cx, "toggle-Right sidebar");
        assert!(cx.debug_bounds("pane-Left sidebar").is_none());
        assert!(cx.debug_bounds("pane-Right sidebar").is_some());
        let left = cx.debug_bounds("toggle-Left sidebar").unwrap();
        let tabs = cx.debug_bounds("tab-Untitled 1").unwrap();
        let add = cx.debug_bounds("new-tab").unwrap();
        assert_eq!(add.size, size(px(28.), px(28.)));
        assert!(left.right() <= tabs.left() && tabs.right() <= add.left());
        assert!(add.right() <= cx.debug_bounds("pane-Right sidebar").unwrap().left() - px(6.));
        click(cx, "tab-Untitled 1");
        cx.simulate_keystrokes("home enter");
        assert!(cx.debug_bounds("Cart").is_some());
        click(cx, "close-Cart");
        assert!(cx.debug_bounds("Checkout").is_some());
        click(cx, "toggle-Right sidebar");
        assert_eq!(
            cx.debug_bounds("Checkout").unwrap().size.width,
            cx.debug_bounds("story-stage").unwrap().size.width - px(ACTIVITY_BAR_WIDTH)
        );
        click(cx, "toggle-Right sidebar");
        click(cx, "activity-Plan");
        assert!(cx.debug_bounds("Plan").is_some());
        assert!(cx.debug_bounds("pane-Right sidebar").is_none());
        assert!(cx.debug_bounds("Checkout").is_some());
    }
}
