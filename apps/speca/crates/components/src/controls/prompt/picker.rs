use std::rc::Rc;

use gpui::{
    App, Div, Entity, FocusHandle, FontWeight, Role, SharedString, Stateful, Window, div,
    prelude::*, px, transparent_black,
};

use super::{Listener, PromptAction, PromptMenu};
use crate::{
    Icon, Orientation, OverlayAlign, OverlaySide, Placement, Popover, Select, Slider, Theme,
    UiText,
    controls::{interactive, tabs::group_focus},
};

pub(super) struct ModelPicker {
    pub models: Vec<SharedString>,
    pub model: usize,
    pub efforts: Vec<SharedString>,
    pub effort: usize,
    pub action: Rc<Listener<PromptAction>>,
    pub menu: Option<PromptMenu>,
    pub theme: Theme,
}

impl ModelPicker {
    pub fn trigger(
        mut self,
        disabled: bool,
        compact: bool,
        show_effort: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let disabled = disabled || self.models.is_empty();
        self.model = self.model.min(self.models.len().saturating_sub(1));
        self.effort = self.effort.min(self.efforts.len().saturating_sub(1));
        let theme = self.theme;
        if self.efforts.len() < 2 || self.models.is_empty() {
            return Select::new("model", self.models)
                .selected(self.model)
                .placeholder("Model")
                .small(true)
                .disabled(disabled)
                .on_select(move |i, w, cx| (self.action)(&PromptAction::SelectModel(*i), w, cx))
                .render(theme, window, cx)
                .when(compact, |s| s.min_w_0().px_1().meta_text())
                .aria_label("Model")
                .debug_selector(|| "prompt-model".into());
        }
        let model = self.models[self.model].clone();
        let effort = self.efforts[self.effort].clone();
        let trigger = interactive("model".into(), Role::Button, theme, disabled)
            .aria_label("Model and reasoning effort")
            .aria_value(format!("{model}, {effort}"))
            .debug_selector(|| "prompt-model".into())
            .rounded(px(Theme::RADIUS_LG))
            .bg(transparent_black())
            .when(!disabled, |s| s.hover(|s| s.bg(theme.accent)))
            .h(px(Theme::SMALL_CONTROL_HEIGHT))
            .px(px(10.))
            .gap(px(6.))
            .ui_text()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .when(compact, |s| {
                s.flex_shrink_1()
                    .min_w_0()
                    .meta_text()
                    .text_color(theme.foreground.blend(theme.muted_foreground.opacity(0.45)))
                    .px(px(5.))
                    .gap(px(6.))
            })
            .child(div().min_w_0().truncate().child(model))
            .when(show_effort, |s| {
                s.child(
                    div()
                        .text_color(theme.muted_foreground)
                        .when(compact, |s| s.font_weight(FontWeight::NORMAL).flex_none())
                        .child(effort),
                )
            })
            .child(
                Icon::ChevronDown.render(if compact { 12. } else { 16. }, theme.muted_foreground),
            );
        if disabled {
            return trigger;
        }
        let focus = window
            .use_keyed_state("effort-focus", cx, |_, cx| {
                cx.focus_handle().tab_index(0).tab_stop(true)
            })
            .read(cx)
            .clone();
        let pinned = self.menu.is_some();
        Popover::new("model-picker", trigger, Panel(self, focus.clone()))
            .pinned(pinned)
            .placement(Placement {
                align: if compact {
                    OverlayAlign::End
                } else {
                    OverlayAlign::Start
                },
                ..Placement::new(OverlaySide::Top)
            })
            .initial_focus(&focus)
            .compact(px(254.), "Model and reasoning effort")
            .render(
                Theme {
                    muted: theme.accent,
                    ..theme
                },
                window,
                cx,
            )
            .when(compact, |s| s.min_w_0())
    }

    fn settings(
        self,
        page: Entity<bool>,
        slider: FocusHandle,
        choose_focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let theme = self.theme;
        let effort = self.efforts[self.effort].clone();
        let model = self.models[self.model].clone();
        let icon = |id: &'static str, label: &'static str, glyph: Icon, color| {
            interactive(id.into(), Role::Button, theme, false)
                .aria_label(label)
                .debug_selector(move || id.into())
                .size(px(24.))
                .rounded(px(Theme::RADIUS_LG))
                .justify_center()
                .hover(|s| s.bg(theme.accent))
                .child(glyph.render(16., color))
        };
        let lowest = self.action.clone();
        let reset = self.action.clone();
        let low = icon(
            "effort-low",
            "Use lowest effort",
            Icon::Lightning,
            theme.foreground,
        )
        .on_click(move |_, w, cx| {
            if self.effort != 0 {
                lowest(&PromptAction::SelectEffort(0), w, cx);
            }
        });
        let reset = icon(
            "effort-reset",
            "Reset model and effort",
            Icon::Reset,
            theme.muted_foreground,
        )
        .on_click(move |_, w, cx| {
            if self.model != 0 {
                reset(&PromptAction::SelectModel(0), w, cx);
            }
            if self.effort != 1 {
                reset(&PromptAction::SelectEffort(1), w, cx);
            }
        });
        let choose = interactive("choose-model".into(), Role::Button, theme, false)
            .track_focus(&choose_focus.clone().tab_stop(true))
            .aria_label("Choose model")
            .aria_value(model.clone())
            .debug_selector(|| "choose-model".into())
            .flex_col()
            .justify_center()
            .w(px(116.))
            .h(px(37.))
            .rounded(px(6.))
            .bg(theme.muted)
            .hover(|s| s.bg(theme.accent))
            .ui_text()
            .font_weight(FontWeight::MEDIUM)
            .child(effort.clone())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(2.))
                    .w_full()
                    .px_1()
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(theme.muted_foreground)
                    .child(div().truncate().child(model))
                    .child(Icon::ChevronRight.render(12., theme.muted_foreground)),
            )
            .on_click(move |_, _, cx| {
                page.update(cx, |show, cx| {
                    *show = true;
                    cx.notify()
                })
            });
        let track = Slider::new("effort", self.effort as f32)
            .limits(0., (self.efforts.len() - 1) as f32)
            .effort_style(effort)
            .focus_handle(&slider)
            .on_change(move |value, w, cx| {
                (self.action)(&PromptAction::SelectEffort(value.start as usize), w, cx)
            })
            .render(theme, window, cx)
            .debug_selector(|| "prompt-effort".into());
        div()
            .flex()
            .flex_col()
            .px_3()
            .pt_2()
            .pb(px(13.))
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .child(low)
                    .child(choose)
                    .child(reset),
            )
            .child(track)
    }

    fn list(self, page: Entity<bool>, handles: &Rc<[FocusHandle]>) -> Div {
        let theme = self.theme;
        let selected = handles[self.model].clone();
        let back = move |focus: &FocusHandle, window: &mut Window, cx: &mut App| {
            page.update(cx, |show, cx| {
                *show = false;
                cx.notify()
            });
            focus.focus(window, cx);
        };
        let escape = back.clone();
        let cancel = back.clone();
        let previous = selected.clone();
        let header = interactive("back".into(), Role::Button, theme, false)
            .aria_label("Back")
            .debug_selector(|| "model-back".into())
            .h(px(Theme::SMALL_CONTROL_HEIGHT))
            .px_2()
            .gap_2()
            .rounded(px(Theme::RADIUS_SM))
            .hover(|s| s.bg(theme.accent))
            .focus_visible(|s| s.bg(theme.accent).shadow(Vec::new()))
            .font_weight(FontWeight::MEDIUM)
            .child(Icon::ChevronLeft.render(16., theme.muted_foreground))
            .child("Model")
            .on_click(move |_, w, cx| cancel(&previous, w, cx));
        let rows = self.models.into_iter().enumerate().map(|(i, label)| {
            let handler = self.action.clone();
            let target = handles[i].clone();
            let checked = i == self.model;
            let back = back.clone();
            let row = interactive(i.into(), Role::ListBoxOption, theme, false)
                .aria_label(label.clone())
                .aria_selected(checked)
                .debug_selector(move || format!("prompt-model-{i}"))
                .h(px(Theme::SMALL_CONTROL_HEIGHT))
                .px_2()
                .justify_between()
                .rounded(px(Theme::RADIUS_SM))
                .hover(|s| s.bg(theme.accent))
                .focus_visible(|s| s.bg(theme.accent).shadow(Vec::new()))
                .child(div().truncate().child(label))
                .when(checked, |s| {
                    s.child(Icon::CheckRegular.render(16., theme.foreground))
                })
                .on_click(move |_, w, cx| {
                    if !checked {
                        handler(&PromptAction::SelectModel(i), w, cx);
                    }
                    back(&target, w, cx);
                });
            group_focus(row, handles, i, checked, Orientation::Vertical)
        });
        div()
            .flex()
            .flex_col()
            .p_1()
            .ui_text()
            .font_weight(FontWeight::NORMAL)
            .on_key_down(move |event, w, cx| {
                if event.keystroke.key == "escape" {
                    escape(&selected, w, cx);
                    cx.stop_propagation();
                }
            })
            .child(header)
            .child(
                div()
                    .id("models")
                    .role(Role::ListBox)
                    .aria_label("Model")
                    .flex()
                    .flex_col()
                    .children(rows),
            )
    }
}

#[derive(IntoElement)]
struct Panel(ModelPicker, FocusHandle);

impl RenderOnce for Panel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let models = matches!(self.0.menu, Some(PromptMenu::Models));
        let page = window.use_keyed_state("choosing-model", cx, |_, _| models);
        let handles = window.use_keyed_state(("model-focus", self.0.models.len()), cx, |_, cx| {
            (0..self.0.models.len())
                .map(|_| cx.focus_handle().tab_index(0))
                .collect::<Rc<[_]>>()
        });
        let handles = handles.read(cx);
        if *page.read(cx) {
            self.0.list(page, handles)
        } else {
            let focus = handles[self.0.model].clone();
            self.0.settings(page, self.1, &focus, window, cx)
        }
    }
}
