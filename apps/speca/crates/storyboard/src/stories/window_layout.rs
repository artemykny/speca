use std::rc::Rc;

use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{DropdownMenu, Icon, MenuItem, OverlaySide, Placement, Resizable, Theme, Tooltip};
use gpui::{
    AnyElement, Context, Div, FontWeight, KeyDownEvent, Role, SharedString, Stateful,
    Transformation, Window, container_query, div, prelude::*, px, radians, rgb,
};

pub(super) const STORY: Story = Story::page(
    Section::Screens,
    "Window layout",
    Icon::Grid,
    "Switch views in the activity bar, resize sidebars or open and close tabs.",
    render,
)
.cases(&["Sidebars open", "Sidebars closed"]);

const MIN_LEFT: f32 = 184.;
const MIN_RIGHT: f32 = 220.;
const MIN_WORKSPACE: f32 = 320.;
const ACTIVITY_BAR_WIDTH: f32 = 46.;
const ACTIVITIES: [(&str, Icon); 4] = [
    ("Workspace", Icon::Folder),
    ("Plans", Icon::Pencil),
    ("Changes", Icon::GitDiff),
    ("Version control", Icon::Branch),
];
const TAB_WIDTH: f32 = 152.;
const TAB_GAP: f32 = 3.;
const EXAMPLES: &[&str] = &["Cart", "Checkout", "Orders"];
const LEFT: &str = "Left sidebar";
const RIGHT: &str = "Right sidebar";

fn tab_name(id: usize) -> SharedString {
    if let Some(&name) = EXAMPLES.get(id) {
        name.into()
    } else {
        format!("Untitled {}", id - EXAMPLES.len() + 1).into()
    }
}

struct Navigation {
    tabs: Vec<usize>,
    history: Vec<usize>,
    position: usize,
    next_id: usize,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            tabs: (0..EXAMPLES.len()).collect(),
            history: vec![0],
            position: 0,
            next_id: EXAMPLES.len(),
        }
    }
}

impl Navigation {
    fn current(&self) -> Option<usize> {
        self.history.get(self.position).copied()
    }

    fn visit(&mut self, id: usize) {
        if self.current() != Some(id) {
            self.history.truncate(self.position + 1);
            self.position = self.history.len();
            self.history.push(id);
        }
    }

    fn add(&mut self) {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(id);
        self.visit(id);
    }

    fn close(&mut self, index: usize) {
        let id = self.tabs.remove(index);
        if self.current() == Some(id)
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

fn column() -> Div {
    div().size_full().flex().flex_col()
}

fn header() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(46.))
        .px(px(8.))
}

fn button(label: impl Into<SharedString>, t: Theme) -> Stateful<Div> {
    let label = label.into();
    div()
        .id(label.clone())
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .h(px(28.))
        .rounded(px(8.))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
}

fn action(label: &'static str, t: Theme) -> Stateful<Div> {
    button(label, t).hover(|s| s.bg(t.secondary))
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
        .pt(px(7.))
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
                    let item = action(name, t)
                        .debug_selector(move || format!("activity-{name}"))
                        .aria_expanded(active)
                        .size(px(32.))
                        .when(active, |s| s.bg(t.accent))
                        .child(icon.render(18., color))
                        .on_click(cx.listener(move |g, _, _, cx| {
                            g.story.set("activity", index);
                            set_panel(g, LEFT, !active, compact);
                            cx.notify();
                        }));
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
    let button = action(label, t)
        .debug_selector(move || format!("toggle-{label}"))
        .aria_expanded(open)
        .w(px(28.))
        .child(panel_icon(label, 16., t))
        .on_click(cx.listener(move |g, _, _, cx| {
            set_panel(g, label, !open, compact);
            cx.notify();
        }));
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
            let arrow = icon.render(14., t.muted_foreground);
            controls = controls.child(if let Some(index) = destination {
                action(name, t)
                    .debug_selector(move || name.into())
                    .w(px(28.))
                    .child(arrow)
                    .on_click(cx.listener(move |g, _, _, cx| {
                        navigate(g, cx, |nav| nav.position = index);
                    }))
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .size(px(28.))
                    .items_center()
                    .justify_center()
                    .opacity(0.35)
                    .child(arrow)
                    .into_any_element()
            });
        }
    }
    controls
}

fn tab_strip(
    tabs: &[usize],
    current: Option<usize>,
    available: f32,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Div {
    const MIN_TAB: f32 = 108.;
    let total = (MIN_TAB + TAB_GAP) * tabs.len() as f32;
    let compact = tabs.len() > 1 && available < total + 36.;
    let count = if compact {
        1.
    } else {
        tabs.len().max(1) as f32
    };
    let show_label = available
        >= if compact {
            TAB_WIDTH + 96.
        } else {
            total + 96.
        };
    let add_width = if show_label { 96. } else { 36. };
    let width = ((available - add_width) / count - TAB_GAP)
        .floor()
        .min(TAB_WIDTH);
    let handles: Rc<[_]> = tabs
        .iter()
        .map(|&id| {
            window
                .use_keyed_state(("layout-tab-focus", id), cx, |_, cx| {
                    cx.focus_handle().tab_index(0)
                })
                .read(cx)
                .clone()
        })
        .collect();
    let mut list = div()
        .id("documents")
        .role(Role::TabList)
        .aria_label("Open tabs")
        .flex()
        .items_center()
        .gap(px(TAB_GAP));
    for (index, &id) in tabs.iter().enumerate() {
        let active = Some(id) == current;
        if compact && !active {
            continue;
        }
        let name = tab_name(id);
        let color = if active {
            t.foreground
        } else {
            t.muted_foreground
        };
        let trigger = button(name.clone(), t)
            .w(px(width - 26.))
            .pl(px(9.))
            .justify_start()
            .text_color(color)
            .child(Icon::FileText.render(15., color))
            .child(div().min_w_0().flex_1().truncate().child(name.clone()));
        let select = if compact {
            let menu = tabs.iter().map(|&id| MenuItem::new(id, tab_name(id)));
            let trigger = trigger.child(Icon::ChevronDown.render(12., color));
            DropdownMenu::new("open-tabs", trigger, menu)
                .on_select(
                    cx.listener(|g, id: &usize, _, cx| navigate(g, cx, |nav| nav.visit(*id))),
                )
                .render(t, window, cx)
        } else {
            let handles = handles.clone();
            trigger
                .role(Role::Tab)
                .aria_selected(active)
                .track_focus(&handles[index].clone().tab_stop(active))
                .on_click(cx.listener(move |g, _, _, cx| navigate(g, cx, |nav| nav.visit(id))))
                .on_key_down(cx.listener(move |g, event: &KeyDownEvent, window, cx| {
                    let next = match event.keystroke.key.as_str() {
                        "left" if index > 0 => index - 1,
                        "right" if index + 1 < handles.len() => index + 1,
                        _ => return,
                    };
                    handles[next].focus(window, cx);
                    navigate(g, cx, |nav| nav.visit(nav.tabs[next]));
                    cx.stop_propagation();
                }))
        };
        let close = button(format!("Close {name}"), t)
            .size(px(20.))
            .rounded(px(5.))
            .debug_selector(move || format!("close-{}", tab_name(id)))
            .hover(|s| s.bg(t.foreground.opacity(0.1)))
            .child(Icon::Close.render(12., t.muted_foreground))
            .on_click(cx.listener(move |g, _, _, cx| navigate(g, cx, |nav| nav.close(index))));
        list = list.child(
            div()
                .id(("tab", id))
                .debug_selector(move || format!("tab-{name}"))
                .flex()
                .items_center()
                .flex_none()
                .gap(px(2.))
                .w(px(width))
                .rounded(px(8.))
                .when(active, |s| s.bg(t.secondary))
                .hover(|s| s.bg(t.secondary))
                .child(select)
                .child(close),
        );
    }
    let add = action("New tab", t)
        .debug_selector(|| "new-tab".into())
        .rounded_full()
        .text_color(t.muted_foreground)
        .child(Icon::Plus.render(16., t.muted_foreground))
        .when_else(
            show_label,
            |s| s.px(px(10.)).child("New tab"),
            |s| s.w(px(28.)),
        )
        .on_click(cx.listener(|g, _, _, cx| navigate(g, cx, Navigation::add)));
    div()
        .flex()
        .h_full()
        .items_center()
        .min_w_0()
        .gap(px(TAB_GAP))
        .debug_selector(|| "layout-tabs".into())
        .when(!tabs.is_empty(), |s| s.child(list))
        .child(add)
}

fn panel_icon(label: &str, size: f32, t: Theme) -> gpui::Svg {
    Icon::PanelLeft
        .render(size, t.muted_foreground)
        .when(label == RIGHT, |s| {
            s.with_transformation(Transformation::rotate(radians(std::f32::consts::PI)))
        })
}

fn region(label: impl Into<SharedString>, icon: gpui::Svg, t: Theme) -> impl IntoElement {
    let label = label.into();
    container_query(move |size, _, _| {
        column()
            .id(label.clone())
            .debug_selector({
                let label = label.clone();
                move || label.to_string()
            })
            .items_center()
            .justify_center()
            .gap(px(4.))
            .child(icon.mb(px(6.)))
            .child(div().font_weight(FontWeight::MEDIUM).child(label))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(t.muted_foreground)
                    .child(format!(
                        "{:.0} × {:.0}",
                        f32::from(size.width),
                        f32::from(size.height)
                    )),
            )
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

fn render(_: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let gallery = cx.entity();
    container_query(move |size, window, cx| {
        gallery.update(cx, |g, cx| layout(g, size.width.into(), window, cx))
    })
    .into_any_element()
}

fn layout(g: &Gallery, width: f32, window: &mut Window, cx: &mut Context<Gallery>) -> Div {
    let t = g.theme;
    let compact = width < MIN_LEFT + MIN_WORKSPACE + MIN_RIGHT;
    let initial = usize::from(g.story.case == 0);
    let left_open = g.story.value_or(LEFT, initial) != 0;
    let right_open = g.story.value_or(RIGHT, initial) != 0 && !(compact && left_open);
    let center_min = if compact { 256. } else { MIN_WORKSPACE };
    let left = if left_open {
        let limit = width - center_min - if right_open { MIN_RIGHT } else { 0. };
        let initial = (width * 0.2).round().min(232.);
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
    let toolbar = || {
        header()
            .pt(px(1.))
            .border_b_1()
            .border_color(t.border.opacity(0.6))
    };
    let mut title = toolbar().gap(px(6.));
    let document = region(
        current
            .map(tab_name)
            .unwrap_or_else(|| "No open tabs".into()),
        Icon::FileText.render(24., t.muted_foreground),
        t,
    );
    // Keep the bar under the window controls whichever pane holds them.
    let activity = left_open.then(|| g.story.value("activity"));
    let with_bar = div()
        .flex()
        .flex_1()
        .min_h_0()
        .child(activity_bar(activity, compact, t, window, cx));
    let (left_panel, document) = if let Some(index) = activity {
        let (name, icon) = ACTIVITIES[index];
        let panel = with_bar.child(region(name, icon.render(24., t.muted_foreground), t));
        (
            Some(sidebar(LEFT, toolbar().child(controls), panel)),
            document.into_any_element(),
        )
    } else {
        title = title.child(controls);
        (None, with_bar.child(document).into_any_element())
    };
    let gallery = cx.entity();
    title = title.child(
        container_query(move |size, window, cx| {
            gallery.update(cx, |_, cx| {
                tab_strip(&tabs, current, size.width.into(), t, window, cx)
            })
        })
        .flex_1()
        .min_w_0(),
    );
    let right_panel = if right_open {
        Some(sidebar(
            RIGHT,
            header().justify_end().child(right_toggle),
            region(RIGHT, panel_icon(RIGHT, 24., t), t),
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
    column()
        .bg(t.background)
        .text_color(t.foreground)
        .text_size(px(13.))
        .line_height(px(19.))
        .child(body)
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, size};

    fn click(cx: &mut VisualTestContext, label: &'static str) {
        let target = cx.debug_bounds(label).unwrap().center();
        cx.simulate_click(target, Modifiers::none());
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
            assert_eq!(lights.origin - origin, point(px(16.), px(15.)));
            assert_eq!(lights.size, size(px(60.), px(14.)));
            let toggle = cx.debug_bounds("toggle-Left sidebar").unwrap();
            assert_eq!(toggle.center() - origin, point(px(104.), px(23.)));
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
            assert_eq!(cx.debug_bounds(tab).unwrap().size.width, px(TAB_WIDTH));
        }
        let bar = cx.debug_bounds("layout-activity-bar").unwrap();
        assert_eq!(bar.left(), stage.left());
        assert_eq!(bar.size.width, px(ACTIVITY_BAR_WIDTH));
        assert_eq!(bar.right(), cx.debug_bounds("Workspace").unwrap().left());
        for name in ["layout-activity-bar", "Workspace", "Cart", RIGHT] {
            let placeholder = cx.debug_bounds(name).unwrap();
            assert_eq!(placeholder.top(), stage.top() + px(46.));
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
        click(cx, "activity-Plans");
        assert_eq!(cx.debug_bounds("Plans"), Some(sidebar));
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
        click(cx, "activity-Version control");
        assert_eq!(cx.debug_bounds("Version control"), Some(sidebar));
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
        cx.simulate_keystrokes("right right");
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
        click(cx, "activity-Plans");
        assert!(cx.debug_bounds("Plans").is_some());
        assert!(cx.debug_bounds("pane-Right sidebar").is_none());
        assert!(cx.debug_bounds("Checkout").is_some());
    }
}
