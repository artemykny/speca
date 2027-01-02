use std::rc::Rc;

use super::{Listener, Prompt, PromptAction};
use crate::{
    Icon, OverlayAlign, OverlaySide, Placement, Popover, Theme, UiText,
    controls::popover::option_row,
};
use gpui::{
    App, Bounds, Div, FocusHandle, FontWeight, MouseButton, Pixels, Role, ScrollHandle,
    SharedString, Stateful, Window, canvas, deferred, div, prelude::*, px,
};

pub(super) struct Commands {
    items: Vec<(&'static str, Icon, &'static str)>,
    select: Rc<Listener<str>>,
}

impl Prompt {
    /// Render a list of slash commands with a fixed selection, independently of editor focus.
    pub fn command_menu(
        items: &[(&'static str, Icon, &'static str)],
        selected: usize,
        width: Pixels,
        theme: Theme,
    ) -> Stateful<Div> {
        Commands::menu(items, selected, width, theme, |row, _, _| row)
    }

    /// Each entry supplies the command (including /), its icon, and a short description.
    pub fn slash_commands(
        mut self,
        items: impl IntoIterator<Item = (&'static str, Icon, &'static str)>,
        select: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.commands = Some(Commands {
            items: items.into_iter().collect(),
            select: Rc::new(select),
        });
        self
    }
}

#[derive(Default)]
struct State {
    bounds: Bounds<Pixels>,
    query: SharedString,
    selected: usize,
    dismissed: bool,
    scroll: ScrollHandle,
}

impl Commands {
    fn menu(
        items: &[(&'static str, Icon, &'static str)],
        selected: usize,
        width: Pixels,
        t: Theme,
        bind: impl Fn(Stateful<Div>, usize, &'static str) -> Stateful<Div>,
    ) -> Stateful<Div> {
        let show_descriptions = width >= px(310.);
        Popover::surface(t)
            .id("slash-commands")
            .role(Role::ListBox)
            .aria_label("Chat commands")
            .debug_selector(|| "slash-commands".into())
            .p_1()
            .w(width.min(px(if show_descriptions { 338. } else { 162. })))
            .overflow_y_scroll()
            .children(
                items
                    .iter()
                    .enumerate()
                    .map(|(i, &(name, icon, description))| {
                        let row = option_row(i, false)
                            .role(Role::ListBoxOption)
                            .aria_label(name)
                            .aria_description(description)
                            .aria_selected(i == selected)
                            .debug_selector(move || {
                                format!("slash-{}", name.trim_start_matches('/'))
                            })
                            .cursor_pointer()
                            .gap(px(8.))
                            .h(px(30.))
                            .when(i == selected, |s| s.bg(t.accent).aria_active_descendant())
                            .child(icon.render(
                                15.,
                                if selected == i {
                                    t.blue()
                                } else {
                                    t.muted_foreground
                                },
                            ))
                            .child(
                                div()
                                    .flex_none()
                                    .min_w(px(106.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(name),
                            )
                            .when(show_descriptions, |s| {
                                s.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .meta_text()
                                        .text_color(t.muted_foreground)
                                        .child(description),
                                )
                            });
                        bind(row, i, name)
                    }),
            )
    }

    pub(super) fn render(
        mut self,
        mut prompt: Prompt,
        focus: FocusHandle,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let state = window.use_keyed_state("slash", cx, |_, _| State::default());
        if prompt.value.starts_with('/') {
            let query = prompt.value.to_ascii_lowercase();
            self.items.retain(|(name, _, _)| name.starts_with(&query));
        } else {
            self.items.clear();
        }
        let count = self.items.len();
        let (target, selected, scroll, active) = state.update(cx, |state, _| {
            if state.query != prompt.value {
                state.query = prompt.value.clone();
                state.selected = 0;
                state.dismissed = false;
                state.scroll.set_offset(Default::default());
            }
            state.selected = state.selected.min(count.saturating_sub(1));
            let active = count != 0 && !state.dismissed;
            (state.bounds, state.selected, state.scroll.clone(), active)
        });
        // Clicking Send transfers focus before the click reaches the button.
        let open = active && focus.is_focused(window);
        if active {
            let select = self.select.clone();
            let action = prompt.action;
            let name = self.items[selected].0;
            prompt.action = Rc::new(move |event, w, cx| match event {
                PromptAction::Submit => select(name, w, cx),
                _ => action(event, w, cx),
            });
        }
        let bounds = state.clone();
        let editor = prompt
            .composer(focus.clone(), t, window, cx)
            .relative()
            .child(
                canvas(
                    |_, _, _| (),
                    move |area, _, window, cx| {
                        bounds.update(cx, |s, _| {
                            if s.bounds != area {
                                s.bounds = area;
                                if open {
                                    window.on_next_frame(|w, _| w.refresh());
                                }
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            );
        if !open {
            return editor;
        }

        let above = target.top();
        let below = window.viewport_size().height - target.bottom();
        let side = if above >= below {
            OverlaySide::Top
        } else {
            OverlaySide::Bottom
        };
        let placement = Placement {
            align: OverlayAlign::Start,
            ..Placement::new(side)
        };
        let outside = state.clone();
        let list = Self::menu(
            &self.items,
            selected,
            target.size.width,
            t,
            |row, i, name| {
                let hover = state.clone();
                let select = self.select.clone();
                row.on_mouse_move(move |_, _, cx| {
                    if hover.read(cx).selected != i {
                        hover.update(cx, |s, cx| {
                            s.selected = i;
                            cx.notify();
                        });
                    }
                })
                .on_click(move |_, w, cx| select(name, w, cx))
            },
        )
        .max_h((above.max(below) - px(12.)).clamp(px(40.), px(260.)))
        .track_scroll(&scroll)
        .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
        .on_mouse_down_out(move |event, _, cx| {
            if !target.contains(&event.position) {
                outside.update(cx, |s, cx| {
                    s.dismissed = true;
                    cx.notify();
                });
            }
        });
        let command = self.items[selected].0;
        editor
            .child(deferred(placement.anchor(target).child(list)).with_priority(2))
            .capture_key_down(move |event, window, cx| {
                let key = &event.keystroke;
                if !focus.is_focused(window) || key.modifiers.modified() {
                    return;
                }
                match key.key.as_str() {
                    "escape" => state.update(cx, |s, cx| {
                        s.dismissed = true;
                        cx.notify();
                    }),
                    "up" | "down" => state.update(cx, |s, cx| {
                        let delta = if key.key == "up" { count - 1 } else { 1 };
                        s.selected = (s.selected + delta) % count;
                        s.scroll.scroll_to_item(s.selected);
                        cx.notify();
                    }),
                    "tab" => (self.select)(command, window, cx),
                    _ => return,
                }
                window.prevent_default();
                cx.stop_propagation();
            })
    }
}
