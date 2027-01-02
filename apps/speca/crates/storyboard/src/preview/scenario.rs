mod map;

use super::{action, row};
use crate::{Catalog, Choice, Gallery, Symbol};
use gpui::{Context, Div, FontWeight, Role, Window, div, prelude::*, px};
use std::rc::Rc;

impl<C: Catalog> Gallery<C> {
    // Rebuild the preview and its comparison on every transition. Only the
    // visited steps carry over, including repeated visits after a retry.
    fn step(&mut self, next: Option<usize>, cx: &mut Context<Self>) {
        let mut history = std::mem::take(&mut self.story.history);
        let case = match next {
            Some(case) => {
                if self.story.case != case {
                    history.push(self.story.case);
                }
                case
            }
            None => {
                let Some(previous) = history.pop() else {
                    return;
                };
                previous
            }
        };
        self.set_story(self.story.definition, case, cx);
        self.story.history = history;
    }

    pub(super) fn scenario_navigation(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let t = self.theme;
        let story = self.story.definition;
        let step = Choice {
            id: story.name,
            labels: story.cases,
            selected: self.story.case,
            select: Rc::new(cx.listener(|g, index: &usize, _, cx| g.step(Some(*index), cx))),
        };
        let back = if let Some(&previous) = self.story.history.last() {
            let name = story.cases[previous];
            action("scenario-back", "Back", t)
                .debug_selector(|| "scenario-back".into())
                .aria_label(format!("Back to {name}"))
                .h(px(28.))
                .px(px(5.))
                .child("Back")
                .on_click(cx.listener(|g, _, _, cx| g.step(None, cx)))
                .into_any_element()
        } else {
            row()
                .px(px(5.))
                .opacity(0.5)
                .child("Back")
                .into_any_element()
        };
        let mode = Choice {
            id: "scenario-view",
            labels: &["Preview", "Map"],
            selected: usize::from(self.map_open),
            select: Rc::new(cx.listener(|g, index: &usize, _, cx| {
                g.map_open = *index == 1;
                cx.notify();
            })),
        };
        div()
            .id("scenario-navigation")
            .role(Role::Navigation)
            .aria_label("Scenario navigation")
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            .bg(t.sidebar)
            .border_l_1()
            .border_color(t.border)
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .when(
                self.review.is_none() && !self.picking && self.picked.is_none(),
                |s| {
                    s.child(
                        row()
                            .justify_center()
                            .pt_3()
                            .child(t.widgets.composition(t, mode).aria_label("Scenario view")),
                    )
                },
            )
            .child(
                div()
                    .flex_none()
                    .p_3()
                    .child(
                        div()
                            .pb_2()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Current step"),
                    )
                    .child(
                        t.widgets
                            .select(t, step, window, cx)
                            .aria_label("Scenario step")
                            .debug_selector(|| "scenario-step".into())
                            .w_full(),
                    ),
            )
            .child(self.next_steps(cx))
            .child(
                row()
                    .justify_between()
                    .px_2()
                    .py_2()
                    .text_size(px(12.))
                    .border_t_1()
                    .border_color(t.border)
                    .child(back)
                    .child(
                        action("scenario-restart", "Restart scenario", t)
                            .debug_selector(|| "scenario-restart".into())
                            .gap_1()
                            .h(px(28.))
                            .px(px(5.))
                            .child(t.widgets.symbol(Symbol::Reset, 14., t.muted_foreground))
                            .child("Restart")
                            .on_click(cx.listener(move |g, _, _, cx| g.set_story(story, 0, cx))),
                    ),
            )
    }

    fn next_steps(&self, cx: &Context<Self>) -> Div {
        let t = self.theme;
        let choices = self.story.definition.choices[self.story.case];
        let panel = div().flex().flex_col().flex_1().min_h_0().pt_2().pb_2();
        if choices.is_empty() {
            return panel.child(
                row()
                    .id("scenario-end")
                    .role(Role::Status)
                    .debug_selector(|| "scenario-end".into())
                    .gap_2()
                    .px_3()
                    .child(t.widgets.symbol(Symbol::Check, 16., t.muted_foreground))
                    .child("End of scenario"),
            );
        }
        panel
            .child(
                div()
                    .px_3()
                    .pb_1()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Next steps"),
            )
            .child(
                div()
                    .id(("next-steps", self.story.case))
                    .debug_selector(|| "scenario-choices".into())
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .px_3()
                    .py_1()
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .children(choices.iter().enumerate().map(|(index, &(label, next))| {
                        let primary = index == 0;
                        let color = if primary {
                            t.primary_foreground
                        } else {
                            t.foreground
                        };
                        div()
                            .id(("scenario-choice", index))
                            .role(Role::Button)
                            .aria_label(label)
                            .tab_index(0)
                            .cursor_pointer()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_between()
                            .rounded(px(7.))
                            .debug_selector(move || label.to_owned())
                            .min_h(px(34.))
                            .line_height(px(17.))
                            .text_size(px(12.5))
                            .px(px(10.))
                            .py_1()
                            .border_1()
                            .border_color(if primary { t.primary } else { t.border })
                            .bg(if primary { t.primary } else { t.background })
                            .text_color(color)
                            .hover(|s| {
                                s.bg(if primary {
                                    t.primary.opacity(0.85)
                                } else {
                                    t.secondary
                                })
                            })
                            .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
                            .child(div().min_w_0().child(label))
                            .child(t.widgets.symbol(Symbol::ChevronRight, 14., color))
                            .on_click(cx.listener(move |g, _, _, cx| g.step(Some(next), cx)))
                    })),
            )
    }
}
