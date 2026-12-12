use crate::{
    Gallery,
    catalog::{Control, StoryState},
    sidebar::action,
};
use components::{Icon, Switch, Tabs, Theme};
use gpui::{
    Bounds, Context, Div, FontWeight, Hsla, Stateful, Window, canvas, div, fill, point, prelude::*,
    px, size,
};

fn row() -> Div {
    div().flex().flex_none().items_center()
}

fn tool(name: &'static str, icon: Icon, theme: Theme, selected: bool) -> Stateful<Div> {
    let color = if selected {
        theme.primary
    } else {
        theme.muted_foreground
    };
    action(name, name, theme)
        .size(px(30.))
        .justify_center()
        .when(selected, |s| s.bg(theme.accent))
        .child(icon.render(17., color))
        .tooltip(move |_, cx| cx.new(|_| Tooltip(name, theme)).into())
}

struct Tooltip(&'static str, Theme);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .py_1()
            .px_2()
            .bg(self.1.foreground)
            .text_color(self.1.background)
            .text_size(px(12.))
            .child(self.0)
    }
}

fn dots(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut y = bounds.top() + px(10.);
            while y < bounds.bottom() {
                let mut x = bounds.left() + px(10.);
                while x < bounds.right() {
                    let dot = Bounds::new(point(x, y), size(px(1.5), px(1.5)));
                    window.paint_quad(fill(dot, color).corner_radii(px(0.75)));
                    x += px(18.);
                }
                y += px(18.);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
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

impl Gallery {
    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let story = self.story.definition;
        let (expand_label, expand_icon) = if self.expanded {
            ("Exit focus mode", Icon::Collapse)
        } else {
            ("Focus on preview", Icon::Expand)
        };
        row()
            .h(px(52.))
            .px(px(18.))
            .border_b_1()
            .border_color(t.border)
            .gap(px(10.))
            .when(!self.expanded, |s| {
                s.child(
                    tool("Toggle sidebar", Icon::PanelLeft, t, false).on_click(cx.listener(
                        |gallery, _, _, cx| {
                            gallery.show_sidebar = !gallery.show_sidebar;
                            cx.notify();
                        },
                    )),
                )
            })
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(t.muted_foreground)
                    .child(story.group),
            )
            .child(Icon::ChevronRight.render(12., t.muted_foreground))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(13.))
                    .child(story.name),
            )
            .child(div().flex_1())
            .child(
                action("theme", "Switch color theme", t)
                    .h(px(30.))
                    .px_2()
                    .gap(px(7.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(
                        if t.dark { Icon::Moon } else { Icon::Sun }.render(17., t.muted_foreground),
                    )
                    .child(if t.dark { "Dark" } else { "Light" })
                    .on_click(cx.listener(|gallery, _, _, cx| {
                        gallery.theme = if gallery.theme.dark {
                            Theme::light()
                        } else {
                            Theme::dark()
                        };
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

    fn preview_bar(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let definition = self.story.definition;
        row()
            .h(px(45.))
            .px_4()
            .gap_5()
            .border_b_1()
            .border_color(t.border)
            .when(definition.cases.is_empty(), |s| {
                s.child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(13.))
                        .child("Preview"),
                )
            })
            .child(
                div()
                    .id("story-cases")
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_5()
                    .overflow_x_scroll()
                    .children(definition.cases.iter().enumerate().map(|(i, &name)| {
                        tab(name, self.story.case == i, t).on_click(cx.listener(
                            move |gallery, _, _, cx| {
                                gallery.story = StoryState::new(definition, i);
                                gallery.show_actions = false;
                                cx.notify();
                            },
                        ))
                    })),
            )
            .when(!definition.full, |s| {
                s.child(
                    tool("Toggle dot grid", Icon::Grid, t, self.grid).on_click(cx.listener(
                        |gallery, _, _, cx| {
                            gallery.grid = !gallery.grid;
                            cx.notify();
                        },
                    )),
                )
            })
            .child(
                action("reset", "Reset preview", t)
                    .h(px(30.))
                    .px(px(7.))
                    .gap(px(6.))
                    .text_size(px(13.))
                    .text_color(t.muted_foreground)
                    .child(Icon::Reset.render(15., t.muted_foreground))
                    .child("Reset")
                    .on_click(cx.listener(|gallery, _, _, cx| {
                        gallery.story = StoryState::new(definition, gallery.story.case);
                        gallery.show_actions = false;
                        cx.notify();
                    })),
            )
    }

    fn canvas(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let story = self.story.definition;
        // Reset window-local editor, popup and scroll state along with the story model.
        let preview_id = ("preview", self.story.state::<()>(cx).entity_id());
        let preview =
            window.with_element_namespace(preview_id, |window| (story.render)(self, window, cx));
        let content = div()
            .id(preview_id)
            .font_family(components::FONT_FAMILY)
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden();
        let content = if story.full {
            content.child(preview)
        } else {
            // Let tall examples grow from the top instead of clipping the first row.
            content
                .when(self.grid, |s| {
                    s.bg(t.sidebar.opacity(0.55))
                        .child(dots(t.muted_foreground.opacity(0.22)))
                })
                .child(
                    div()
                        .id("component-viewport")
                        .size_full()
                        .overflow_y_scroll()
                        .debug_selector(|| "preview-viewport".into())
                        .child(
                            div()
                                .min_h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .px_4()
                                .py(px(6.))
                                .debug_selector(|| "preview-content".into())
                                .child(preview),
                        ),
                )
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .border_1()
            .rounded(px(11.))
            .border_color(t.border)
            .overflow_hidden()
            .when(!story.full || !story.cases.is_empty(), |s| {
                s.child(self.preview_bar(cx))
            })
            .child(content)
    }

    fn control(&self, width: f32, control: &'static Control, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let (name, widget) = match *control {
            Control::Choice(name, options, _) => {
                let choices = Tabs::new(name, options, self.story.value(name))
                    .on_select(cx.listener(move |gallery, i: &usize, _, cx| {
                        gallery.story.set(name, *i);
                        cx.notify();
                    }))
                    .render(t)
                    .aria_label(name);
                (name, choices)
            }
            Control::Toggle(name, _) => {
                let on = self.story.enabled(name);
                let toggle = Switch::new(name, on)
                    .on_click(cx.listener(move |gallery, _, _, cx| {
                        gallery.story.set(name, usize::from(!on));
                        cx.notify();
                    }))
                    .render(t)
                    .aria_label(name);
                (name, toggle)
            }
        };
        row()
            .h(px(52.))
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .w(px(width))
                    .flex_none()
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(13.))
                    .child(name),
            )
            .child(
                div()
                    .id(name)
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_x_scroll()
                    .child(widget.flex_none()),
            )
    }

    fn inspector(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let actions = &self.story.actions;
        let controls = if self.story.case == 0 {
            self.story.definition.controls
        } else {
            &[]
        };
        let interactive = self.story.definition.interactive;
        let log = interactive && (self.show_actions || controls.is_empty());
        let height = (controls.len().max(2) as f32 * 52.)
            .min(f32::from(window.viewport_size().height) * 0.32);
        let header = row()
            .h(px(43.))
            .gap_6()
            .border_b_1()
            .border_color(t.border)
            .when(!controls.is_empty(), |s| {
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
                            gallery.story.actions.clear();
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
        let body = div()
            .id(if log { "actions" } else { "controls" })
            .h(px(height))
            .overflow_y_scroll();
        div().flex_none().mt(px(16.)).child(header).child(if log {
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
                        .child(Icon::ArrowRight.render(14., t.primary))
                        .child(message.clone())
                }))
        } else {
            let width = if self.show_sidebar && window.viewport_size().width < px(940.) {
                80.
            } else {
                145.
            };
            body.children(
                controls
                    .iter()
                    .map(|control| self.control(width, control, cx)),
            )
        })
    }

    pub fn preview(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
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
            .child(self.toolbar(cx))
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
                    .when(
                        !self.expanded
                            && !story.full
                            && (story.interactive
                                || (self.story.case == 0 && !story.controls.is_empty())),
                        |s| s.child(self.inspector(window, cx)),
                    ),
            )
    }
}
