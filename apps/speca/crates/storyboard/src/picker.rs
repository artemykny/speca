use crate::{Gallery, catalog::composition_name, preview::tool};
use components::{Icon, Theme};
use gpui::{
    Anchor, App, ClipboardItem, Context, DefiniteLength, Div, DivInspectorState, Edges, ElementId,
    Empty, FontWeight, InspectorElementId, Length, Pixels, Refineable, Style, Window, anchored,
    canvas, div, outline, point, prelude::*, px, rgba,
};

pub(super) struct Target {
    path: String,
    source: String,
}

impl Target {
    fn from_element(id: &InspectorElementId, gallery: &Gallery) -> Option<Self> {
        // Everything before the preview (including entity IDs) belongs to the gallery.
        let ids = &id.path.global_id;
        let root = ids.iter().position(|id| {
            matches!(id,
                ElementId::NamedInteger(name, _) if name == "preview"
            )
        })?;
        let story = gallery.story.definition;
        let mut path = vec![story.section.name().to_owned()];
        if story.group != story.section.name() {
            path.push(story.group.to_owned());
        }
        path.push(story.name.to_owned());
        if let Some(case) = story.cases.get(gallery.story.case) {
            path.push(case.to_string());
        }
        if story.composable {
            path.push(composition_name(gallery.structure).to_owned());
        }
        for element in &ids[root + 1..] {
            match element {
                ElementId::View(_) | ElementId::FocusHandle(_) => continue,
                ElementId::Name(s) if s == "component-viewport" => continue,
                // GPUI inserts the Rust type of each RenderOnce wrapper into the path.
                ElementId::Name(s) if s.starts_with("components::controls::") => continue,
                _ => path.push(element.to_string()),
            }
        }
        let location = id.path.source_location;
        let file = location.file().replace('\\', "/");
        let (_, relative) = file.rsplit_once("crates/")?;
        if relative == "storyboard/src/stage.rs" {
            return None;
        }
        let source = format!(
            "apps/speca/crates/{relative}:{}:{}",
            location.line(),
            location.column()
        );
        if id.instance_id > 0 {
            path.push(format!("#{}", id.instance_id + 1));
        }
        Some(Self {
            path: path.join(" / "),
            source,
        })
    }

    fn copy(&self, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(format!(
            "{}\n{}",
            self.path, self.source
        )));
    }
}

fn spacing(edges: Edges<Pixels>) -> String {
    let Edges {
        top,
        right,
        bottom,
        left,
    } = edges;
    if top != bottom || left != right {
        format!("{top} {right} {bottom} {left}")
    } else if top == left {
        top.to_string()
    } else {
        format!("{top} {left}")
    }
}

pub(super) fn install(cx: &mut App) {
    cx.register_inspector_element::<DivInspectorState, _, _>(|_, _| {
        |id, state, window, cx| {
            let Some(root) = window.root::<Gallery>().flatten() else {
                return Empty.into_any_element();
            };
            let gallery = root.read(cx);
            let Some(target) = Target::from_element(&id, gallery) else {
                return Empty.into_any_element();
            };
            let t = gallery.theme;
            let bounds = state.bounds;
            let mut style = Style::default();
            style.refine(&state.base_style);
            let padding = style
                .padding
                .to_pixels(bounds.size.map(Into::into), window.rem_size());
            let margin = style.margin.map(|side| match side {
                Length::Definite(DefiniteLength::Absolute(value)) => {
                    value.to_pixels(window.rem_size())
                }
                _ => px(0.),
            });
            let story = gallery.story.definition.name;
            let label = match target.path.rsplit(" / ").next() {
                Some(part) if part != story => format!("{story} / {part}"),
                _ => story.to_owned(),
            };
            let source = target
                .source
                .strip_prefix("apps/speca/crates/")
                .unwrap_or(&target.source);
            let info = div()
                .debug_selector(|| "component-info".into())
                .max_w(px(400.))
                .px_3()
                .py_2()
                .rounded(px(7.))
                .shadow(t.popup_shadows())
                .bg(t.popover)
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(t.muted_foreground)
                .child(
                    div()
                        .flex()
                        .gap_4()
                        .justify_between()
                        .text_color(t.foreground)
                        .child(
                            div()
                                .max_w(px(240.))
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(label),
                        )
                        .child(format!(
                            "{} × {}",
                            f32::from(bounds.size.width),
                            f32::from(bounds.size.height)
                        )),
                )
                .child(source.to_owned())
                .when(margin.max() > px(0.), |s| {
                    s.child(format!("Margin   {}", spacing(margin)))
                })
                .when(padding.max() > px(0.), |s| {
                    s.child(format!("Padding   {}", spacing(padding)))
                });
            let layers = canvas(
                |_, _, _| (),
                move |_, _, window, _| {
                    let positive = margin.map(|value| (*value).max(px(0.)));
                    if positive.max() > px(0.) {
                        window.paint_quad(
                            outline(
                                bounds.extend(positive),
                                rgba(0xf3a34d66),
                                Default::default(),
                            )
                            .border_widths(positive),
                        );
                    }
                    if padding.max() > px(0.) {
                        window.paint_quad(
                            outline(bounds, rgba(0x82c45c66), Default::default())
                                .border_widths(padding),
                        );
                    }
                    window.paint_quad(outline(bounds, t.ring, Default::default()));
                },
            );
            div()
                .child(layers)
                .child(
                    anchored()
                        .anchor(Anchor::BottomLeft)
                        .attach(bounds, Anchor::TopLeft)
                        .offset(point(px(0.), px(-8.)))
                        .snap_to_window_with_margin(px(8.))
                        .child(info),
                )
                .into_any_element()
        }
    });
    cx.set_inspector_renderer(Box::new(|inspector, window, cx| {
        if inspector.is_picking() {
            return div()
                .children(inspector.render_inspector_states(window, cx))
                .into_any_element();
        }
        let id = inspector.active_element_id().cloned();
        // GPUI temporarily removes the inspector from the window while rendering it.
        window.defer(cx, move |window, cx| {
            if let Some(root) = window.root::<Gallery>().flatten() {
                root.update(cx, |gallery, cx| {
                    if !gallery.picking {
                        return;
                    }
                    gallery.stop_picking(window, cx);
                    if let Some(target) = id.and_then(|id| Target::from_element(&id, gallery)) {
                        target.copy(cx);
                        gallery.picked = Some(target);
                    }
                    cx.notify();
                });
            }
        });
        Empty.into_any_element()
    }));
}

impl Gallery {
    pub fn start_picking(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picked = None;
        self.review = None;
        self.picking = true;
        window.focus(&self.focus, cx);
        window.toggle_inspector(cx);
        cx.notify();
    }

    pub fn stop_picking(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picking {
            window.toggle_inspector(cx);
            self.picking = false;
        }
        self.picked = None;
    }

    pub fn picker_bar(&self, t: Theme, cx: &Context<Self>) -> Div {
        let bar = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_1()
            .min_w_0()
            .text_size(px(13.));
        if let Some(target) = &self.picked {
            bar.child(Icon::Check.render(16., t.foreground))
                .child("Copied")
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(t.muted_foreground)
                        .child(target.path.clone()),
                )
                .child(
                    tool("Copy path", Icon::Copy, t, false).on_click(cx.listener(|g, _, _, cx| {
                        if let Some(target) = &g.picked {
                            target.copy(cx);
                        }
                    })),
                )
                .child(
                    tool("Dismiss path", Icon::Close, t, false).on_click(cx.listener(
                        |g, _, _, cx| {
                            g.picked = None;
                            cx.notify();
                        },
                    )),
                )
        } else {
            bar.child(Icon::Button.render(17., t.foreground))
                .child("Click a component to copy its path")
                .child(
                    div()
                        .text_color(t.muted_foreground)
                        .child("Scroll for parent · Esc to cancel"),
                )
        }
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext, point, px, size};

    #[gpui::test]
    fn select_parent_in_window_layout_without_switching_tabs(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, "Window layout");
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.run_until_parked();
        let select = cx.debug_bounds("Select").unwrap();
        let position = cx.debug_bounds("tab-Checkout").unwrap().center();
        cx.simulate_click(select.center(), Modifiers::none());
        cx.simulate_mouse_move(position, None, Modifiers::none());
        let child = cx.debug_bounds("component-info").unwrap();
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(36.))),
            ..Default::default()
        });
        let parent = cx.debug_bounds("component-info").unwrap();
        assert!(parent.size.height > child.size.height);
        cx.simulate_click(position, Modifiers::none());
        let path = cx.read_from_clipboard().unwrap().text().unwrap();
        assert!(path.starts_with(
            "Views / Window / Window layout / Sidebars open / Composed / left-split / right-split / documents / tab-1 / Checkout\napps/speca/crates/components/src/controls/tabs.rs:"
        ), "{path}");
        assert!(cx.debug_bounds("entity-Design/Payment form").is_some());
    }

    #[gpui::test]
    fn inspect_the_selected_structure_slot(cx: &mut TestAppContext) {
        use crate::tests::{click, focus_story};

        let (_, cx) = focus_story(cx, "Window layout");
        cx.simulate_resize(size(px(1160.), px(780.)));
        click(cx, "toggle-Structure");
        let position = cx.debug_bounds("slot-Document").unwrap().center();
        click(cx, "Select");
        cx.simulate_mouse_move(position, None, Modifiers::none());
        cx.simulate_click(position, Modifiers::none());
        let path = cx.read_from_clipboard().unwrap().text().unwrap();
        assert!(
            path.starts_with("Views / Window / Window layout / Sidebars open / Structure / "),
            "{path}"
        );
        assert!(path.lines().next().unwrap().contains("Document"), "{path}");
    }

    #[gpui::test]
    fn inspect_button_without_activating_or_moving_it(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Button");
        let select = cx.debug_bounds("Select").unwrap();
        let button = cx.debug_bounds("example-button-0").unwrap();
        cx.simulate_click(select.center(), Modifiers::none());
        assert_eq!(cx.debug_bounds("example-button-0").unwrap(), button);
        cx.simulate_mouse_move(button.center(), None, Modifiers::none());
        assert!(cx.debug_bounds("component-info").is_some());
        cx.simulate_click(button.center(), Modifiers::none());
        let path = cx.read_from_clipboard().unwrap().text().unwrap();
        assert!(
            path.contains("Components / Button / Playground / example-0"),
            "{path}"
        );
        assert!(
            path.contains("apps/speca/crates/components/src/controls/button.rs:"),
            "{path}"
        );
        gallery.read_with(cx, |g, _| {
            assert!(g.story.actions.is_empty());
            assert!(!g.picking);
            assert!(g.picked.is_some());
        });
        cx.simulate_keystrokes("escape");
        cx.simulate_click(button.center(), Modifiers::none());
        gallery.read_with(cx, |g, _| {
            assert!(g.picked.is_none());
            assert!(g.expanded);
            assert_eq!(g.story.actions.len(), 1);
        });
    }
}
