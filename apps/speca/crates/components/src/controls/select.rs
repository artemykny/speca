use std::rc::Rc;

use gpui::{
    Anchor, App, Bounds, Div, ElementId, FocusHandle, FontWeight, MouseButton, Pixels, Role,
    ScrollHandle, SharedString, Stateful, Window, anchored, canvas, deferred, div, point,
    prelude::*, px,
};

use super::{Input, InputGroup, Listener, input::input_border};
use crate::{Icon, Theme};

#[derive(Clone)]
pub struct SelectOption {
    label: SharedString,
    group: Option<SharedString>,
    shortcut: Option<SharedString>,
    disabled: bool,
}

impl SelectOption {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            group: None,
            shortcut: None,
            disabled: false,
        }
    }

    pub fn group(mut self, name: impl Into<SharedString>) -> Self {
        self.group = Some(name.into());
        self
    }

    pub fn shortcut(mut self, text: impl Into<SharedString>) -> Self {
        self.shortcut = Some(text.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Into<SharedString>> From<T> for SelectOption {
    fn from(label: T) -> Self {
        Self::new(label)
    }
}

pub struct SelectStyle;
pub type Select = Picker<SelectStyle>;

#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum Kind {
    Select,
    Native,
    Combo,
    Command,
}

pub struct Picker<Style> {
    _style: std::marker::PhantomData<Style>,
    id: ElementId,
    items: Vec<SelectOption>,
    selected: Vec<usize>,
    disabled: bool,
    invalid: bool,
    small: bool,
    pill: bool,
    placeholder: SharedString,
    empty: SharedString,
    focus: Option<FocusHandle>,
    on_select: Rc<Listener<usize>>,
    pub(super) on_clear: Option<Rc<Listener<()>>>,
    pub(super) chips: bool,
}

struct ListState {
    open: bool,
    query: Option<String>,
    highlighted: Option<usize>,
    focus: FocusHandle,
    bounds: Bounds<Pixels>,
    scroll: ScrollHandle,
}

impl ListState {
    fn toggle(&mut self, selected: Option<usize>, cx: &mut gpui::Context<Self>) {
        if self.open {
            self.close();
        } else {
            self.open = true;
            self.highlighted = selected;
        }
        cx.notify();
    }

    fn close(&mut self) {
        self.query = None;
        self.open = false;
        self.highlighted = None;
    }
}

impl Select {
    /// Compact toolbar trigger. Keep the menu clear of the neighboring controls.
    pub fn pill(mut self) -> Self {
        self.pill = true;
        self.small = true;
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.render_picker(Kind::Select, theme, window, cx)
    }
}

impl<Style> Picker<Style> {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SelectOption>>,
    ) -> Self {
        Self {
            _style: std::marker::PhantomData,
            id: id.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected: vec![],
            disabled: false,
            invalid: false,
            small: false,
            pill: false,
            placeholder: "".into(),
            empty: "No results.".into(),
            focus: None,
            on_select: Rc::new(|_, _, _| {}),
            on_clear: None,
            chips: false,
        }
    }

    pub fn selected(mut self, selected: impl Into<Option<usize>>) -> Self {
        self.selected = selected.into().into_iter().collect();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }

    pub fn focus_handle(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Rc::new(handler);
        self
    }

    pub(super) fn set_chips(&mut self, values: impl IntoIterator<Item = usize>) {
        self.chips = true;
        self.selected = values.into_iter().collect();
    }

    pub(super) fn render_picker(
        self,
        kind: Kind,
        theme: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let search = matches!(kind, Kind::Combo | Kind::Command);
        let command = kind == Kind::Command;
        let model = window.use_keyed_state(self.id.clone(), cx, |_, cx| ListState {
            open: false,
            query: None,
            highlighted: None,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            bounds: Bounds::default(),
            scroll: ScrollHandle::new(),
        });
        if self.disabled {
            model.update(cx, |state, _| state.close());
        }
        let state = model.read(cx);
        let focus = self.focus.clone().unwrap_or_else(|| state.focus.clone());
        let target = state.bounds;
        let open = command || state.open;
        let scroll = state.scroll.clone();
        let query = state.query.as_deref().unwrap_or_default();
        let visible = if command {
            command_matches(&self.items, query)
        } else {
            matches_for(&self.items, query)
        };
        let enabled: Vec<_> = visible
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, i)| !self.items[i].disabled)
            .map(|(row, index)| (index, row, self.items[index].label.clone()))
            .collect();
        let selected = self.selected.first().copied();
        // A combobox can highlight the input itself. Filtering does not select
        // the first match until the user moves onto a row.
        let highlighted = if kind == Kind::Combo && open {
            state.highlighted
        } else {
            state.highlighted.or(selected)
        }
        .filter(|i| enabled.iter().any(|(index, _, _)| index == i))
        .or_else(|| {
            enabled
                .first()
                .filter(|_| kind != Kind::Combo)
                .map(|item| item.0)
        });
        let choose: Rc<Listener<usize>> = {
            let model = model.clone();
            let handler = self.on_select.clone();
            let focus = focus.clone();
            Rc::new(move |index, window, cx| {
                model.update(cx, |state, cx| {
                    if command {
                        state.highlighted = Some(*index);
                    } else {
                        state.close();
                    }
                    cx.notify();
                });
                if !command {
                    window.focus(&focus, cx);
                }
                handler(index, window, cx);
            })
        };
        let mut picker = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_col()
            .when(search, |s| s.w_full())
            .min_w_0()
            .role(if command {
                Role::Group
            } else if search {
                Role::EditableComboBox
            } else {
                Role::ComboBox
            })
            .aria_expanded(open)
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.foreground)
            .when(command, |s| {
                s.p_1()
                    .rounded(px(Theme::RADIUS_3XL))
                    .overflow_hidden()
                    .bg(theme.popover)
            });
        let frame = PickerFrame {
            theme,
            kind,
            model,
            focus,
            choose,
            highlighted,
            open,
        };
        picker = if search {
            picker.child(self.search_field(&frame, window, cx))
        } else {
            self.trigger(picker, &frame, window)
        };
        if !self.disabled {
            picker = frame.keyboard(picker, enabled, scroll.clone());
        }
        let model = frame.model.clone();
        let bounds = model.clone();
        let borderless = search || self.pill;
        picker = picker.child(
            canvas(
                |_, _, _| (),
                move |area, _, _, cx| {
                    // The absolute canvas covers the padding box inside the trigger's border.
                    bounds.update(cx, |state, _| {
                        state.bounds = if borderless {
                            area
                        } else {
                            area.dilate(px(1.))
                        };
                    });
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        );
        if !open {
            return picker;
        }
        let list = self.options(&frame, visible, scroll);
        if command {
            return picker.child(list);
        }
        let native = kind == Kind::Native;
        let popup = list
            .debug_selector(|| "picker-popup".into())
            .when(kind == Kind::Combo, |s| {
                let model = model.clone();
                s.on_hover(move |over, window, cx| {
                    // GPUI ends hover when a key hides the pointer. Keep the row
                    // that the keyboard handler just highlighted in that case.
                    if !*over && !window.last_input_was_keyboard() {
                        model.update(cx, |state, cx| {
                            state.highlighted = None;
                            cx.notify();
                        });
                    }
                })
            })
            .when(kind == Kind::Select, |s| {
                s.max_h((window.viewport_size().height - px(10.)).max(px(32.)))
            })
            .w(match kind {
                Kind::Select => target.size.width.max(px(144.)),
                Kind::Combo if !self.chips => target.size.width - px(1.),
                _ => target.size.width,
            })
            .rounded(px(if native {
                Theme::RADIUS_LG
            } else {
                Theme::RADIUS_2XL
            }))
            .shadow(theme.popup_shadows())
            .bg(theme.popover)
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_mouse_down_out(move |event, _, cx| {
                if !target.contains(&event.position) {
                    model.update(cx, |state, cx| {
                        state.close();
                        cx.notify();
                    });
                }
            });
        let position = if self.pill {
            anchored()
                .attach(target, Anchor::BottomLeft)
                .offset(point(px(0.), px(4.)))
        } else if kind == Kind::Select {
            let index = selected
                .filter(|i| *i < self.items.len())
                .unwrap_or_default();
            let grouped = self.items.iter().any(|item| item.group.is_some());
            let padding = if grouped { 4. } else { 0. };
            let center = select_row_center(&self.items, index) + px(padding);
            let top = target.center().y - center;
            let height = window.viewport_size().height;
            let min_height = px(32. * self.items.len() as f32 + 2. * padding).min(px(100.));
            // Base UI aligns the selected row to the trigger except near the
            // viewport edges, where the menu opens above or below the trigger.
            if window.last_input_was_touch()
                || target.top() < px(20.)
                || target.bottom() > height - px(40.)
                || top + min_height > height - px(10.)
            {
                anchored()
                    .anchor(Anchor::TopCenter)
                    .attach(target, Anchor::BottomCenter)
                    .offset(point(px(0.), px(4.)))
            } else {
                anchored()
                    .position(point(target.left() + px(5. - padding), top))
                    .snap_to_window_with_margin(px(5.))
            }
        } else {
            // The combobox list aligns with the input inside the group's left border.
            let inset = if kind == Kind::Combo && !self.chips {
                1.
            } else {
                0.
            };
            anchored().attach(target, Anchor::BottomLeft).offset(point(
                px(inset),
                px(if kind == Kind::Combo { 6. } else { 4. }),
            ))
        };
        picker.child(deferred(position.child(popup)).priority(2))
    }

    fn selected_label(&self) -> Option<SharedString> {
        self.selected
            .first()
            .and_then(|&i| self.items.get(i))
            .map(|item| item.label.clone())
    }

    fn search_field(
        &self,
        frame: &PickerFrame,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let theme = frame.theme;
        let command = frame.kind == Kind::Command;
        let current = self.selected_label();
        let model = &frame.model;
        let focus = &frame.focus;
        let query = model.read(cx).query.clone();
        let value = query.unwrap_or_else(|| {
            if command || self.chips {
                String::new()
            } else {
                current
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()
            }
        });
        let change = model.clone();
        let input = Input::new(("query", model.entity_id()), value)
            .placeholder(self.placeholder.clone())
            .focus_handle(focus)
            .disabled(self.disabled)
            .invalid(self.invalid)
            .on_change(move |text, _, cx| {
                change.update(cx, |state, cx| {
                    state.query = Some(text.clone());
                    state.open = true;
                    state.highlighted = None;
                    state.scroll.set_offset(point(px(0.), px(0.)));
                    cx.notify();
                })
            });
        if command {
            let input_theme = Theme {
                muted_foreground: theme.foreground.opacity(0.5),
                ..theme
            };
            return InputGroup::new("editor", input)
                .ring_width(2.)
                .editor_style(|s| s.pr_0().text_size(px(14.)).line_height(px(20.)))
                .inline_start(Icon::Search.render(16., theme.muted_foreground.opacity(0.5)))
                .render(input_theme, window, cx)
                .w_auto()
                .mx_1()
                .mt_1();
        }

        let selected = self.selected.first().copied();
        let clear = self.on_clear.clone().filter(|_| current.is_some());
        let (label, icon) = if clear.is_some() {
            ("Clear", Icon::Close)
        } else {
            ("Show options", Icon::ChevronDown)
        };
        let button = model.clone();
        let input_focus = focus.clone();
        let trigger = div()
            .id("toggle")
            .debug_selector(|| "combobox-toggle".into())
            .role(Role::Button)
            .aria_label(label)
            .size(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(Theme::RADIUS_XL))
            .child(icon.render(
                16.,
                if clear.is_some() {
                    theme.foreground
                } else {
                    theme.muted_foreground
                },
            ))
            .when(!self.disabled, |s| {
                let trigger = s
                    .cursor_pointer()
                    .when(!frame.open || clear.is_some(), |s| {
                        s.hover(|s| s.bg(theme.muted))
                    });
                if let Some(clear) = clear {
                    trigger
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            input_focus.focus(window, cx);
                            button.update(cx, |state, cx| {
                                state.query = None;
                                state.highlighted = None;
                                cx.notify();
                            });
                            clear(&(), window, cx);
                        })
                } else {
                    trigger.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        input_focus.focus(window, cx);
                        button.update(cx, |state, cx| state.toggle(selected, cx));
                    })
                }
            });

        let field = if self.chips {
            self.chip_field(frame, input, window, cx)
                .child(trigger.flex_none())
        } else {
            InputGroup::new("editor", input)
                .inline_end(trigger.mr(px(-4.8)))
                .render(theme, window, cx)
        };
        let show = model.clone();
        let focus = focus.clone();
        field.when(!self.disabled, |s| {
            s.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus, cx);
                show.update(cx, |state, cx| {
                    if !state.open {
                        state.toggle(selected, cx);
                    }
                });
            })
        })
    }

    fn chip_field(
        &self,
        frame: &PickerFrame,
        input: Input,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let theme = frame.theme;
        let chips = self.selected.iter().filter_map(|&index| {
            let item = self.items.get(index)?;
            let remove = frame.choose.clone();
            Some(
                div()
                    .id(("chip", index))
                    .role(Role::Button)
                    .aria_label(format!("Remove {}", item.label))
                    .flex()
                    .items_center()
                    .gap_1()
                    .h(px(21.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .rounded(px(Theme::RADIUS_MD))
                    .pl(px(6.))
                    .pr(px(2.))
                    .bg(theme.secondary)
                    .child(item.label.clone())
                    .child(
                        div()
                            .size(px(18.))
                            .ml(px(-2.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .opacity(0.5)
                            .hover(|s| s.opacity(1.))
                            .child(Icon::Close.render(12., theme.foreground)),
                    )
                    .when_else(
                        !self.disabled,
                        |s| {
                            s.cursor_pointer()
                                .tab_index(0)
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    remove(&index, window, cx);
                                })
                        },
                        |s| s.opacity(0.5),
                    ),
            )
        });
        let field = div()
            .id("editor")
            .role(Role::Group)
            .flex()
            .flex_wrap()
            .items_center()
            .min_h(px(36.))
            .gap_1()
            .py_1()
            .px(px(if self.selected.is_empty() { 10. } else { 4. }))
            .bg(theme.background)
            .children(chips)
            .child(
                input
                    .bordered(false)
                    .render(theme, window, cx)
                    .flex_1()
                    .min_w(px(64.))
                    .h(px(24.))
                    .text_size(px(14.))
                    .line_height(px(20.)),
            );
        input_border(
            field,
            theme,
            self.invalid,
            !self.disabled && frame.focus.is_focused(window),
        )
    }

    fn trigger(
        &self,
        picker: Stateful<Div>,
        frame: &PickerFrame,
        window: &Window,
    ) -> Stateful<Div> {
        let theme = frame.theme;
        let kind = frame.kind;
        let focus = &frame.focus;
        let current = self.selected_label();

        let toggle = frame.model.clone();
        let trigger =
            picker
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .bg(theme.background)
                .h(px(if self.small { 28. } else { 36. }))
                .px(px(if kind == Kind::Native { 10. } else { 12. }))
                .child(
                    div()
                        .truncate()
                        .when(current.is_none(), |s| s.text_color(theme.muted_foreground))
                        .child(current.unwrap_or_else(|| self.placeholder.clone()))
                        .when(kind == Kind::Native, |s| {
                            // A native select sizes to its widest option, even when closed.
                            s.child(div().h_0().invisible().children(self.items.iter().map(
                                |option| {
                                    div()
                                        .when(option.group.is_some(), |s| s.pl(px(14.)))
                                        .child(option.label.clone())
                                },
                            )))
                        }),
                )
                .child(Icon::ChevronDown.render(16., theme.muted_foreground))
                .when_else(
                    !self.disabled,
                    |s| {
                        s.track_focus(focus).cursor_pointer().on_mouse_down(
                            MouseButton::Left,
                            move |_, window, cx| {
                                if window.default_prevented() {
                                    return;
                                }
                                toggle.update(cx, |state, cx| state.toggle(None, cx));
                            },
                        )
                    },
                    |s| s.opacity(0.5),
                );
        let focused = !self.disabled
            && !frame.open
            && focus.is_focused(window)
            && window.last_input_was_keyboard();
        if self.pill {
            return trigger
                .rounded_full()
                .px(px(10.))
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .bg(if frame.open {
                    theme.accent
                } else {
                    theme.secondary
                })
                .when(!self.disabled, |s| s.hover(|s| s.bg(theme.accent)))
                .when(focused, |s| s.shadow(vec![theme.focus_ring(0.3)]));
        }
        input_border(trigger, theme, self.invalid, focused)
    }

    fn options(
        &self,
        frame: &PickerFrame,
        visible: Vec<usize>,
        scroll: ScrollHandle,
    ) -> Stateful<Div> {
        let theme = frame.theme;
        let kind = frame.kind;
        let command = kind == Kind::Command;
        let highlighted = frame.highlighted;
        let mut list = div()
            .id("options")
            .role(Role::ListBox)
            .flex()
            .flex_col()
            .when(
                !visible.is_empty()
                    && (kind != Kind::Select || self.items.iter().any(|i| i.group.is_some())),
                |s| s.p_1(),
            )
            .when(kind != Kind::Select, |s| {
                s.max_h(px(if command { 288. } else { 252. }))
            })
            .text_size(px(14.))
            .font_weight(FontWeight::NORMAL)
            .line_height(px(20.))
            .text_color(theme.foreground)
            .track_scroll(&scroll)
            .overflow_y_scroll()
            .when(visible.is_empty(), |s| {
                s.child(
                    div()
                        .py(px(if command { 24. } else { 8. }))
                        .text_center()
                        .when(!command, |s| s.text_color(theme.muted_foreground))
                        .child(self.empty.clone()),
                )
            });
        let mut last_group = None;
        for index in visible {
            let option = &self.items[index];
            let checked = self.selected.contains(&index);
            let disabled = self.disabled || option.disabled;
            let select = frame.choose.clone();
            let hover = frame.model.clone();
            let mut entry = div().flex_none().flex().flex_col();
            if last_group != option.group {
                entry = entry
                    .when_some(option.group.clone(), |s, label| {
                        s.child(
                            div()
                                .px_2()
                                .py(px(if command || kind == Kind::Combo {
                                    6.
                                } else {
                                    4.
                                }))
                                .when(command || kind == Kind::Native, |s| {
                                    s.font_weight(FontWeight::MEDIUM)
                                })
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(theme.muted_foreground)
                                .child(label),
                        )
                    })
                    .when(option.group.is_none(), |s| {
                        s.child(div().h_px().bg(theme.border).my_1())
                    });
                last_group = option.group.clone();
            }
            let row = div()
                .id(index)
                .role(Role::ListBoxOption)
                .aria_label(option.label.clone())
                .aria_selected(checked)
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .rounded(px(if kind == Kind::Native {
                    4.
                } else {
                    Theme::RADIUS_XL
                }))
                .px_2()
                .when(!command && !checked && option.shortcut.is_none(), |s| {
                    s.pr_8()
                })
                .py(px(6.))
                .text_color(theme.foreground)
                .when(highlighted == Some(index), |s| {
                    s.aria_active_descendant()
                        .bg(if command { theme.muted } else { theme.accent })
                })
                .when_else(
                    disabled,
                    |s| s.opacity(0.5),
                    |s| {
                        s.on_mouse_move(move |_, _, cx| {
                            if hover.read(cx).highlighted != Some(index) {
                                hover.update(cx, |state, cx| {
                                    state.highlighted = Some(index);
                                    cx.notify();
                                });
                            }
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            select(&index, window, cx);
                        })
                    },
                )
                .child(div().truncate().child(option.label.clone()))
                .when(checked && option.shortcut.is_none(), |s| {
                    s.child(Icon::CheckRegular.render(16., theme.foreground))
                })
                .when_some(option.shortcut.clone(), |s, shortcut| {
                    s.child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .when(highlighted != Some(index), |s| {
                                s.text_color(theme.muted_foreground)
                            })
                            .child(shortcut),
                    )
                });
            list = list.child(entry.child(row));
        }

        list
    }
}

struct PickerFrame {
    theme: Theme,
    kind: Kind,
    model: gpui::Entity<ListState>,
    focus: FocusHandle,
    choose: Rc<Listener<usize>>,
    highlighted: Option<usize>,
    open: bool,
}

impl PickerFrame {
    fn keyboard(
        &self,
        picker: Stateful<Div>,
        enabled: Vec<(usize, usize, SharedString)>,
        scroll: ScrollHandle,
    ) -> Stateful<Div> {
        let open = self.open;
        let command = self.kind == Kind::Command;
        let search = command || self.kind == Kind::Combo;
        let highlighted = self.highlighted;

        let keyboard = self.model.clone();
        let select = self.choose.clone();

        let combo = self.kind == Kind::Combo;
        picker.capture_key_down(move |event, window, cx| {
            let key = event.keystroke.key.as_str();
            match key {
                "escape" | "tab" if open && !command => {
                    keyboard.update(cx, |state, cx| {
                        state.close();
                        cx.notify();
                    });
                    if key == "tab" {
                        return;
                    }
                }
                "up" | "down" | "home" | "end"
                    if !enabled.is_empty()
                        && (!matches!(key, "home" | "end") || (open && !combo)) =>
                {
                    let len = enabled.len();
                    let current = enabled
                        .iter()
                        .position(|index| Some(index.0) == highlighted);
                    let next = match (key, current) {
                        ("end", _) | ("up", None) => Some(len - 1),
                        ("home", _) | (_, None) => Some(0),
                        (_, Some(index)) if !open => Some(index),
                        ("down", Some(index)) if index + 1 < len => Some(index + 1),
                        ("up", Some(index)) if index > 0 => Some(index - 1),
                        _ if combo => None,
                        _ => current,
                    };
                    keyboard.update(cx, |state, cx| {
                        state.highlighted = next.map(|i| enabled[i].0);
                        state.open = true;
                        if let Some(next) = next {
                            scroll.scroll_to_item(enabled[next].1);
                        }
                        cx.notify();
                    });
                }
                "enter" | "space" if !open && !search => {
                    keyboard.update(cx, |state, cx| {
                        state.open = true;
                        cx.notify();
                    });
                }
                "enter" | "space" if open && (key == "enter" || !search) => {
                    if let Some(index) = highlighted {
                        select(&index, window, cx);
                    } else if combo {
                        keyboard.update(cx, |state, cx| {
                            state.close();
                            cx.notify();
                        });
                    }
                }
                _ if !search
                    && !event.keystroke.modifiers.platform
                    && !event.keystroke.modifiers.control =>
                {
                    let Some(text) = &event.keystroke.key_char else {
                        return;
                    };
                    if text.trim().is_empty() {
                        return;
                    }
                    let prefix = text.to_lowercase();
                    let Some((index, row, _)) = enabled
                        .iter()
                        .find(|(_, _, label)| label.to_lowercase().starts_with(&prefix))
                    else {
                        return;
                    };
                    if open {
                        keyboard.update(cx, |state, cx| {
                            state.highlighted = Some(*index);
                            scroll.scroll_to_item(*row);
                            cx.notify();
                        });
                    } else {
                        select(index, window, cx);
                    }
                }
                _ => return,
            }
            window.prevent_default();
            cx.stop_propagation();
        })
    }
}

fn select_row_center(items: &[SelectOption], index: usize) -> Pixels {
    let mut previous = None;
    let mut center = px(16. + 32. * index as f32);
    for item in items.iter().take(index + 1) {
        if item.group.as_ref() != previous {
            center += px(if item.group.is_some() { 24. } else { 9. });
            previous = item.group.as_ref();
        }
    }
    center
}

fn matches_for(items: &[SelectOption], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| query.is_empty() || item.label.to_lowercase().contains(&query))
        .map(|(index, _)| index)
        .collect()
}

fn command_rank(label: &str, query: &str) -> Option<(u8, bool, usize)> {
    let label = label.to_lowercase();
    // Check for a whole substring before matching individual letters. The
    // first matching letter can be earlier than the best match in the label.
    if label.starts_with(query) {
        return Some((0, label != query, 0));
    }
    if label.contains(query) {
        let word_start = label.split_whitespace().any(|word| word.starts_with(query));
        return Some((if word_start { 1 } else { 2 }, !label.ends_with(query), 0));
    }

    let mut letters = query.chars();
    let (prefix, mut rest) = label.split_once(letters.next()?)?;
    let rank = if prefix.is_empty() {
        3
    } else if prefix.ends_with(char::is_whitespace) {
        4
    } else {
        5
    };
    let mut gaps = 0;
    for letter in letters {
        let (skipped, tail) = rest.split_once(letter)?;
        gaps += skipped.chars().count();
        rest = tail;
    }
    Some((rank, !rest.is_empty(), gaps))
}

fn command_matches(items: &[SelectOption], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return (0..items.len()).collect();
    }

    // cmdk ranks each group by its best match and sorts its rows separately.
    let mut groups = Vec::new();
    let mut start = 0;
    for group in items.chunk_by(|a, b| a.group == b.group) {
        let mut rows = group
            .iter()
            .zip(start..)
            .filter_map(|(item, index)| Some((command_rank(&item.label, &query)?, index)))
            .collect::<Vec<_>>();
        start += group.len();
        if !rows.is_empty() {
            rows.sort_unstable();
            groups.push(rows);
        }
    }
    groups.sort_by_key(|rows| rows[0].0);
    groups
        .into_iter()
        .flatten()
        .map(|(_, index)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_keeps_original_option_indices() {
        let items = ["Draft", "In review", "Approved"].map(SelectOption::new);
        assert_eq!(matches_for(&items, " ReViEw "), [1]);
        assert_eq!(matches_for(&items, ""), [0, 1, 2]);
        assert!(matches_for(&items, "xyz").is_empty());
    }

    #[test]
    fn command_search_ranks_prefixes_and_matches_skipped_letters() {
        let items = ["Create change", "Open review", "View settings"].map(SelectOption::new);
        assert_eq!(command_matches(&items, "v"), [2, 1]);
        assert_eq!(command_matches(&items, "ew"), [1, 2]);
        assert_eq!(command_matches(&items, "vw"), [2, 1]);
        assert_eq!(command_matches(&items, "rev"), [1]);
    }

    #[test]
    fn command_search_orders_whole_groups_by_their_best_match() {
        let items = [
            SelectOption::new("New view").group("Create"),
            SelectOption::new("Overview").group("Workspace"),
            SelectOption::new("View details").group("Workspace"),
            SelectOption::new("Settings").group("Other"),
        ];
        assert_eq!(command_matches(&items, "view"), [2, 1, 0]);
        assert_eq!(command_matches(&items, ""), [0, 1, 2, 3]);
    }

    #[test]
    fn aligns_select_text_after_group_headings_and_separators() {
        let items = [
            SelectOption::new("Draft").group("In progress"),
            SelectOption::new("Review").group("In progress"),
            SelectOption::new("Approved"),
        ];
        assert_eq!(select_row_center(&items, 0), px(40.));
        assert_eq!(select_row_center(&items, 1), px(72.));
        assert_eq!(select_row_center(&items, 2), px(113.));
    }
}
