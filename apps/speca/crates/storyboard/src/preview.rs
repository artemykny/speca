mod scenario;
mod sizing;

use crate::{
    Baseline, Catalog, Choice, Gallery, InputField, Symbol, Theme,
    catalog::{Control, Story, composition_name},
    sidebar::action,
};
use gpui::{
    Bounds, Context, Div, FontWeight, Pixels, Size, Stateful, Window, container_query, div,
    prelude::*, px, size,
};
use std::rc::Rc;

const PREVIEW_BAR: Pixels = px(45.);
const INSPECTOR_MARGIN: Pixels = px(16.);
const INSPECTOR_HEADER: Pixels = px(43.);
const CONTROL_HEIGHT: Pixels = px(52.);

fn has_preview_bar<C: Catalog>(story: &Story<C>) -> bool {
    story.choices.is_empty() && (!story.full || story.composable || !story.cases.is_empty())
}

fn navigation_width<C: Catalog>(story: &Story<C>, window: &Window) -> Pixels {
    if story.choices.is_empty() {
        px(0.)
    } else if window.viewport_size().width < px(1000.) {
        px(176.)
    } else {
        px(212.)
    }
}

fn inspector_height<C: Catalog>(story: &Story<C>, case: usize, window: &Window) -> Option<Pixels> {
    let controls = if case == 0 { story.controls } else { &[] };
    if story.full || (!story.interactive && controls.is_empty()) {
        return None;
    }
    // Keep room for nested props without resizing the preview when a slot changes.
    let min_rows = if controls.iter().any(|c| matches!(c, Control::Slot(..))) {
        3
    } else {
        2
    };
    let height = CONTROL_HEIGHT * controls.len().max(min_rows) as f32;
    Some(height.min(window.viewport_size().height * 0.32))
}

fn row() -> Div {
    div().flex().flex_none().items_center()
}

pub(super) fn tool(
    name: &'static str,
    icon: Symbol,
    theme: Theme,
    selected: bool,
) -> Stateful<Div> {
    let color = if selected {
        theme.primary
    } else {
        theme.muted_foreground
    };
    action(name, name, theme)
        .size(px(30.))
        .justify_center()
        .when(selected, |s| s.bg(theme.accent))
        .child(theme.widgets.symbol(icon, 17., color))
        .tooltip(move |_, cx| cx.new(|_| Tooltip(name.into(), theme)).into())
}

pub(super) struct Tooltip(pub gpui::SharedString, pub Theme);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .py_1()
            .px_2()
            .bg(self.1.foreground)
            .text_color(self.1.background)
            .text_size(px(12.))
            .max_w(px(320.))
            .child(self.0.clone())
    }
}

fn tab(name: &'static str, selected: bool, t: Theme) -> Stateful<Div> {
    action(name, name, t)
        .h_full()
        .rounded_none()
        .border_b_2()
        .border_color(gpui::transparent_black())
        .gap_2()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.muted_foreground)
        .when(selected, |s| {
            s.border_color(t.primary)
                .text_color(t.primary)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .child(name)
}

impl<C: Catalog> Gallery<C> {
    fn toolbar(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let story = self.story.definition;
        let (expand_label, expand_icon) = if self.expanded {
            ("Exit focus mode", Symbol::Collapse)
        } else {
            ("Focus on preview", Symbol::Expand)
        };
        let bar = row()
            .h(px(52.))
            .px(px(18.))
            .border_b_1()
            .border_color(t.border)
            .gap(px(10.));
        if self.picking {
            return bar.child(self.picker_bar(t, cx));
        }
        if self.picked.is_some() {
            return bar
                .child(self.picker_bar(t, cx))
                .child(self.review_tools(cx));
        }
        let compact =
            self.show_sidebar && !self.expanded && window.viewport_size().width < px(1000.);
        let sizing = self.size_menu(compact, window, cx);
        if let Some(review) = &self.review {
            return bar.child(sizing).child(review.toolbar(self, cx));
        }
        bar.when(!self.expanded, |s| {
            s.child(
                tool("Toggle sidebar", Symbol::PanelLeft, t, false).on_click(cx.listener(
                    |gallery, _, _, cx| {
                        gallery.show_sidebar = !gallery.show_sidebar;
                        cx.notify();
                    },
                )),
            )
        })
        .when(!compact, |bar| {
            let path = self.story_path();
            let parent = path.iter().rev().nth(1).copied().unwrap_or(story.group);
            bar.child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.))
                    .text_color(t.muted_foreground)
                    .child(parent),
            )
            .child(
                t.widgets
                    .symbol(Symbol::ChevronRight, 12., t.muted_foreground),
            )
        })
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(13.))
                .child(story.name),
        )
        .child(div().flex_1())
        .when(!self.map_open, |bar| bar.child(sizing))
        .child(self.review_tools(cx))
        .child(div().h(px(18.)).w_px().bg(t.border))
        .child(
            action("theme", "Switch color theme", t)
                .debug_selector(|| "theme".into())
                .h(px(30.))
                .px_2()
                .gap(px(7.))
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .child(t.widgets.symbol(
                    if t.dark { Symbol::Moon } else { Symbol::Sun },
                    17.,
                    t.muted_foreground,
                ))
                .child(if t.dark { "Dark" } else { "Light" })
                .on_click(cx.listener(|gallery, _, _, cx| {
                    gallery.set_dark(!gallery.theme.dark);
                    cx.notify();
                })),
        )
        .child(div().h(px(18.)).w_px().bg(t.border))
        .child(
            tool(expand_label, expand_icon, t, false).on_click(cx.listener(
                |gallery, _, window, cx| {
                    gallery.expanded = !gallery.expanded;
                    window.focus(&gallery.focus, cx);
                    cx.notify();
                },
            )),
        )
    }

    fn case_selector(&self, cx: &Context<Self>) -> impl IntoElement {
        const GAP: Pixels = px(20.);
        let story = self.story.definition;
        let selected = self.story.case;
        let theme = self.theme;
        let choice = Choice {
            id: story.name,
            labels: story.cases,
            selected,
            select: Rc::new(
                cx.listener(move |g, index: &usize, _, cx| g.set_story(story, *index, cx)),
            ),
        };
        let tabs = row()
            .size_full()
            .gap(GAP)
            .children(story.cases.iter().enumerate().map(|(i, &name)| {
                tab(name, selected == i, theme)
                    .debug_selector(move || format!("case-{name}"))
                    .on_click(cx.listener(move |g, _, _, cx| g.set_story(story, i, cx)))
            }));

        container_query(move |size, window, cx| {
            // Reserve the largest label width in every tab so changing cases never
            // switches the selector between the tab strip and the compact menu.
            let labels = story
                .cases
                .iter()
                .map(|&name| {
                    let mut run = window.text_style().to_run(name.len());
                    run.font.weight = FontWeight::SEMIBOLD;
                    window
                        .text_system()
                        .shape_line(name.into(), px(13.), &[run], None)
                        .width
                        .ceil()
                })
                .sum::<Pixels>();
            let gaps = GAP * story.cases.len().saturating_sub(1) as f32;
            if labels + gaps <= size.width {
                return tabs;
            }
            row().size_full().child(
                theme
                    .widgets
                    .select(theme, choice, window, cx)
                    .aria_label("Visual variant")
                    .debug_selector(|| "case-selector".into())
                    .w(size.width.min(px(240.))),
            )
        })
        .flex_1()
        .min_w_0()
        .h_full()
    }

    fn preview_bar(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let definition = self.story.definition;
        let bar = row().h(PREVIEW_BAR).border_b_1().border_color(t.border);
        bar.px_4()
            .gap_5()
            .when(definition.cases.is_empty(), |s| {
                s.child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(13.))
                        .child("Preview"),
                )
            })
            .child(self.case_selector(cx))
            .when(definition.composable, |s| {
                const MODES: &[&str] = &[composition_name(true), composition_name(false)];
                let choice = Choice {
                    id: "composition",
                    labels: MODES,
                    selected: usize::from(!self.structure),
                    select: Rc::new(
                        cx.listener(|g, index: &usize, _, cx| g.set_structure(*index == 0, cx)),
                    ),
                };
                s.child(
                    t.widgets
                        .composition(t, choice)
                        .flex_none()
                        .aria_label("Composition")
                        .debug_selector(|| "composition".into()),
                )
            })
            .when(!definition.full, |s| {
                s.child(
                    tool("Toggle dot grid", Symbol::Grid, t, self.grid).on_click(cx.listener(
                        |gallery, _, _, cx| {
                            gallery.picked = None;
                            gallery.grid = !gallery.grid;
                            cx.notify();
                        },
                    )),
                )
            })
            .child(
                action("reset", "Reset preview", t)
                    .debug_selector(|| "reset-preview".into())
                    .h(px(30.))
                    .px(px(7.))
                    .gap(px(6.))
                    .text_size(px(13.))
                    .text_color(t.muted_foreground)
                    .child(t.widgets.symbol(Symbol::Reset, 15., t.muted_foreground))
                    .child("Reset")
                    .on_click(cx.listener(|gallery, _, _, cx| {
                        gallery.set_story(definition, gallery.story.case, cx);
                    })),
            )
    }

    pub fn stage_bounds(&self) -> Bounds<Pixels> {
        let mut stage = self.preview_scroll.bounds_for_item(0).unwrap_or_default();
        stage.origin += self.preview_scroll.offset();
        stage
    }

    fn canvas(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let story = self.story.definition;
        let frame = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .border_1()
            .rounded(px(11.))
            .border_color(t.border)
            .overflow_hidden()
            .when(has_preview_bar(story), |s| s.child(self.preview_bar(cx)));
        let viewport = if self.map_open {
            self.scenario_map(cx).into_any_element()
        } else {
            self.preview_viewport(window, cx).into_any_element()
        };
        if story.choices.is_empty() {
            return frame.child(viewport);
        }
        frame
            .flex_row()
            .child(div().flex().flex_col().flex_1().min_w_0().child(viewport))
            .child(
                self.scenario_navigation(window, cx)
                    .w(navigation_width(story, window)),
            )
    }

    fn preview_viewport(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let requested = self.preview_size;
        let custom = requested != Size::default();
        let scroll = self.preview_scroll.clone();
        let content = div()
            .debug_selector(|| "story-stage".into())
            .flex()
            .flex_col()
            .flex_none()
            .size_full()
            .when_some(requested.width, |s, width| s.w(width))
            .when_some(requested.height, |s, height| s.h(height))
            .when(custom, |s| {
                s.bg(t.background).shadow(vec![t.surface_ring()])
            })
            .overflow_hidden()
            .child(self.preview_stage(window, cx));
        container_query(move |available, _, _| {
            // Center only where the story fits so its top left stays reachable by scrolling.
            div()
                .id("preview-canvas")
                .debug_selector(|| "preview-canvas".into())
                .flex()
                .size_full()
                .overflow_scroll()
                .track_scroll(&scroll)
                .when(custom, |s| s.bg(t.secondary))
                .when(requested.width.is_some_and(|w| w < available.width), |s| {
                    s.justify_center()
                })
                .when(
                    requested.height.is_some_and(|h| h < available.height),
                    |s| s.items_center(),
                )
                .child(content)
        })
        .flex_1()
        .min_h_0()
    }

    fn control_widget(
        &self,
        key: String,
        control: &'static Control,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let value = self.inspected_property(&key, cx).unwrap_or_default();
        match *control {
            Control::Choice(id, labels, _) | Control::Slot(id, labels, _) => t.widgets.tabs(
                t,
                Choice {
                    id,
                    labels,
                    selected: control.index(&value).unwrap_or_default(),
                    select: Rc::new(cx.listener(move |gallery, i: &usize, _, cx| {
                        gallery.edit_property(&key, control.encode(*i), cx);
                    })),
                },
            ),
            Control::Toggle(name, _) => {
                let on = value.as_bool().unwrap_or_default();
                t.widgets.toggle(
                    t,
                    name,
                    on,
                    Rc::new(cx.listener(move |gallery, _, _, cx| {
                        gallery.edit_property(&key, (!on).into(), cx);
                    })),
                )
            }
            Control::Text(..) | Control::Number(..) => {
                let value = match value {
                    serde_json::Value::String(text) => text,
                    _ => String::new(),
                };
                let bounds = match *control {
                    Control::Number(_, _, min, max) => Some((min, max)),
                    _ => None,
                };
                let invalid = bounds.is_some_and(|(min, max)| {
                    !value.parse::<i32>().is_ok_and(|n| (min..=max).contains(&n))
                });
                let field = InputField {
                    id: key.clone().into(),
                    value,
                    invalid,
                    change: Rc::new(cx.listener(move |gallery, text: &String, _, cx| {
                        gallery.edit_property(&key, text.clone().into(), cx);
                    })),
                };
                t.widgets
                    .input(t, field, window, cx)
                    .when_some(bounds, |field, (min, max)| {
                        let hint = format!("Enter an integer from {min} to {max}");
                        field
                            .max_w(px(112.))
                            .aria_description(hint.clone())
                            .tooltip(move |_, cx| {
                                cx.new(|_| Tooltip(hint.clone().into(), t)).into()
                            })
                    })
            }
        }
    }

    fn control(
        &self,
        width: f32,
        (key, depth, control): (String, usize, &'static Control),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let widget = self.control_widget(key.clone(), control, window, cx);
        let context = key
            .rsplit_once('/')
            .map(|(slot, _)| slot.replace('/', " › "));
        row()
            .h(CONTROL_HEIGHT)
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .w(px(width))
                    .flex_none()
                    .pl(px(depth as f32 * 12.))
                    .pr_2()
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(13.))
                    .when_some(context, |s, slot| {
                        s.child(
                            div()
                                .truncate()
                                .text_ellipsis_start()
                                .text_size(px(11.))
                                .line_height(px(15.))
                                .text_color(t.muted_foreground)
                                .child(slot),
                        )
                    })
                    .child(
                        div()
                            .when(depth != 0, |s| s.truncate())
                            .child(control.name()),
                    ),
            )
            .child(
                div()
                    .id(key.clone())
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .px_1()
                    .overflow_x_scroll()
                    .child(
                        widget
                            .aria_label(key.clone())
                            .flex_none()
                            .debug_selector(move || format!("control-{key}")),
                    ),
            )
    }

    fn inspector(&self, height: Pixels, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let story_id = self.story.state::<()>(cx).entity_id();
        let actions = self
            .inspected_before()
            .map_or(&self.story.actions, |before| before.read(cx).actions());
        let has_controls = self.story.case == 0 && !self.story.definition.controls.is_empty();
        let interactive = self.story.definition.interactive;
        let log = interactive && (self.show_actions || !has_controls);
        let header = row()
            .h(INSPECTOR_HEADER)
            .gap_6()
            .border_b_1()
            .border_color(t.border)
            .when(has_controls, |s| {
                s.child(
                    tab("Controls", !log, t).on_click(cx.listener(|gallery, _, _, cx| {
                        gallery.show_actions = false;
                        cx.notify();
                    })),
                )
            })
            .when(interactive, |s| {
                s.child(
                    tab("Actions", log, t)
                        .child(
                            div()
                                .px(px(6.))
                                .text_size(px(11.))
                                .line_height(px(17.))
                                .rounded(px(5.))
                                .bg(if actions.is_empty() {
                                    t.muted
                                } else {
                                    t.accent
                                })
                                .when(!actions.is_empty(), |s| s.text_color(t.primary))
                                .child(actions.len().to_string()),
                        )
                        .on_click(cx.listener(|gallery, _, _, cx| {
                            gallery.show_actions = true;
                            cx.notify();
                        })),
                )
            })
            .when_some(
                self.review.as_ref().and_then(|r| r.inspector_label()),
                |s, side| {
                    s.child(
                        div()
                            .text_size(px(12.))
                            .text_color(t.muted_foreground)
                            .child(side),
                    )
                },
            )
            .child(div().flex_1())
            .when(!actions.is_empty() && log, |s| {
                s.child(
                    action("clear", "Clear actions", t)
                        .text_size(px(13.))
                        .text_color(t.muted_foreground)
                        .px_2()
                        .py_1()
                        .child("Clear")
                        .on_click(cx.listener(|gallery, _, _, cx| {
                            if let Some(before) = gallery.inspected_before() {
                                before.update(cx, |before, _| before.clear_actions());
                            } else {
                                gallery.story.actions.clear();
                            }
                            cx.notify();
                        })),
                )
            })
            .when(!log, |s| {
                s.when_some(actions.front(), |s, last| {
                    s.child(
                        div()
                            .text_size(px(12.))
                            .text_color(t.muted_foreground)
                            .child(last.clone()),
                    )
                })
            });
        let body_id = (if log { "actions" } else { "controls" }, story_id);
        let body = div().id(body_id).h(height).overflow_y_scroll();
        let inspector = div().flex_none().mt(INSPECTOR_MARGIN).child(header);
        inspector.child(if log {
            body.text_size(px(13.))
                .when(actions.is_empty(), |s| {
                    s.child(
                        div()
                            .py_4()
                            .text_color(t.muted_foreground)
                            .child("Interact with the preview to see events here."),
                    )
                })
                .children(actions.iter().map(|message| {
                    row()
                        .py_2()
                        .gap_2()
                        .border_b_1()
                        .border_color(t.border)
                        .child(t.widgets.symbol(Symbol::ArrowRight, 14., t.primary))
                        .child(message.clone())
                }))
        } else {
            let width = if self.show_sidebar && window.viewport_size().width < px(940.) {
                100.
            } else {
                145.
            };
            window.with_element_namespace(body_id, |window| {
                body.children(
                    self.control_rows(cx)
                        .into_iter()
                        .map(|row| self.control(width, row, window, cx)),
                )
            })
        })
    }

    // The first painted stage already accounts for all fixed spacing and navigation.
    // Only the wrapped heading, case bar and inspector vary across stories.
    pub fn stage_sizes(&self, window: &Window) -> Vec<(&'static str, Size<Pixels>)> {
        let stage = self.preview_scroll.bounds().size;
        let width = stage.width + navigation_width(self.story.definition, window);
        let text_height = |text: &'static str, font_size, line_height, weight| {
            let mut run = window.text_style().to_run(text.len());
            run.font.weight = weight;
            window
                .text_system()
                .shape_text(
                    text.into(),
                    px(font_size),
                    &[run],
                    Some(width + window.pixel_snap(px(1.)) * 2.),
                    None,
                )
                .unwrap_or_default()
                .iter()
                .map(|line| line.size(window.pixel_snap(px(line_height))).height)
                .sum::<Pixels>()
        };
        let overhead = |story: &Story<C>, case| {
            let mut height = if has_preview_bar(story) {
                window.pixel_snap(PREVIEW_BAR)
            } else {
                px(0.)
            };
            if !self.expanded {
                height += text_height(story.name, 24., 32., FontWeight::SEMIBOLD);
                height += text_height(story.description, 14., 20., FontWeight::NORMAL);
                if let Some(body) = inspector_height(story, case, window) {
                    height += window.pixel_snap(INSPECTOR_MARGIN)
                        + window.pixel_snap(INSPECTOR_HEADER)
                        + window.pixel_snap(body);
                }
            }
            height
        };
        let available = stage.height + overhead(self.story.definition, self.story.case);
        let mut sizes = Vec::new();
        for story in C::STORIES {
            for case in 0..story.cases.len().max(1) {
                let height = window.pixel_snap(available - overhead(story, case));
                sizes.push((
                    story.name,
                    size(
                        self.preview_size
                            .width
                            .unwrap_or(width - navigation_width(story, window)),
                        self.preview_size.height.unwrap_or(height),
                    ),
                ));
            }
        }
        sizes
    }

    pub(crate) fn preview(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let story = self.story.definition;
        let inset = if self.expanded {
            12.
        } else if window.viewport_size().width < px(940.) {
            20.
        } else {
            36.
        };
        let heading = div()
            .flex_none()
            .mb(px(22.))
            .child(
                div()
                    .text_size(px(24.))
                    .line_height(px(32.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(story.name),
            )
            .child(
                div()
                    .mt(px(5.))
                    .text_color(t.muted_foreground)
                    .child(story.description),
            );
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(self.toolbar(window, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .px(px(inset))
                    .py(px(inset.min(26.)))
                    .when(!self.expanded, |s| s.child(heading))
                    .child(self.canvas(window, cx))
                    .when_some(
                        inspector_height(story, self.story.case, window).filter(|_| !self.expanded),
                        |s, height| s.child(self.inspector(height, window, cx)),
                    ),
            )
    }
}
