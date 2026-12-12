use components::{
    Accordion, AccordionItem, Alert, AlertVariant, Avatar, Bubble, BubbleVariant, CodeBlock,
    CodeLineVariant, HoverCard, Message, MessageAlign, Progress, Questionnaire,
    QuestionnaireChoice, QuestionnaireItem, QuestionnaireState, Skeleton, Spinner, ToastKind,
    Tooltip, Trace, TraceLine, TraceStatus,
};
use gpui::{ClipboardItem, prelude::*};

use super::{
    Action, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Chat, Context, Div, EFFORTS,
    FontWeight, Icon, MODELS, Panel, Phase, Theme, Window, button, click, column, div, icon,
    model::{Run, SCOPE, TOOLS},
    open, px, row,
};
use crate::stories::code_block::highlight;

pub(super) const SOURCES: [(&str, &str, &str); 3] = [
    (
        "navigation.md",
        "docs/workspace/navigation.md",
        "The active branch appears above the entity tree. Choose the branch control to switch branches. Entities remain grouped by directory.",
    ),
    (
        "branch-switcher.tsx",
        "src/workspace/branch-switcher.tsx",
        "The branch control displays the active branch name and exposes the accessible label “Switch branch”.",
    ),
    (
        "navigation.test.tsx",
        "src/workspace/navigation.test.tsx",
        "The navigation example checks branch visibility, keyboard focus, and narrow layouts.",
    ),
];

pub(super) const PATCH: &str = "export function Navigation() {
  const workspace = useWorkspace()
  const branch = workspace.activeBranch

  return (
    <Sidebar>
      <BranchSwitcher branch={branch} />
      <EntityTree root={workspace.root} />
    </Sidebar>
  )
}";

pub(super) fn code(diff: bool, theme: Theme) -> impl IntoElement {
    let mut block = CodeBlock::new("source", PATCH)
        .title("navigation.tsx")
        .line_numbers(true)
        .small(true)
        .highlight(highlight);
    if diff {
        block = block
            .line_variant(3, CodeLineVariant::Added)
            .line_variant(7, CodeLineVariant::Added);
    }
    block.render(theme)
}

impl Chat {
    pub(super) fn run(
        &self,
        index: usize,
        run: &Run,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let t = self.theme;
        let request = &run.request;
        let blocked = self.conversation().busy();
        let footer = row()
            .gap_0()
            .child(format!(
                "{} · {}",
                MODELS[request.model], EFFORTS[request.effort]
            ))
            .child(
                icon("Edit message", Icon::Pencil)
                    .icon_color(t.muted_foreground)
                    .disabled(blocked)
                    .on_click(click(cx, move |chat, window, cx| {
                        chat.edit = Some(index);
                        let request = &chat.history[chat.active].runs[index].request;
                        chat.draft.prompt.clone_from(&request.prompt);
                        chat.draft.files.clone_from(&request.files);
                        chat.draft.model = request.model;
                        chat.draft.effort = request.effort;
                        chat.draft.require_approval = request.require_approval;
                        if let Some(focus) = &chat.focus {
                            window.focus(focus, cx);
                        }
                    }))
                    .render(t)
                    .when(!blocked, |trigger| {
                        Tooltip::new(("edit-tip", index), trigger, "Edit message")
                            .render(t, window, cx)
                    }),
            );
        let mut user = Message::new()
            .align(MessageAlign::End)
            .header("You")
            .bubble(
                Bubble::new(request.prompt.clone())
                    .variant(BubbleVariant::Secondary)
                    .max_width_fraction(0.92),
            )
            .footer(footer);
        if !request.files.is_empty() {
            user = user.child(self.files(&request.files, false, cx));
        }
        let status = row()
            .child(
                div()
                    .text_color(t.foreground)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Speca"),
            )
            .child("·")
            .child(run.phase.status())
            .when(run.phase.running(), |s| {
                s.child(Spinner::new().size(12.).color(t.muted_foreground).render(t))
            });
        let mut answer = Message::new()
            .avatar(
                Avatar::new("")
                    .render(Theme {
                        border: t.border.blend(t.primary.opacity(0.19)),
                        ..t
                    })
                    .bg(t.primary.opacity(0.1))
                    .child(Icon::Robot.render(14., t.primary)),
            )
            .avatar_background(t.primary.opacity(0.1))
            .content_gap(16.)
            .avatar_at_top(true)
            .inset(false)
            .header(status);
        if run.phase == Phase::Clarification {
            answer = answer.child(
                Questionnaire::new("clarify", &run.answers)
                    .item(
                        QuestionnaireItem::new("scope", "What should this review cover?")
                            .description("I will use this scope to prepare the plan.")
                            .choice(QuestionnaireChoice::new(SCOPE, SCOPE))
                            .choice(QuestionnaireChoice::new(
                                "Keyboard access and narrow layouts",
                                "Keyboard access and narrow layouts",
                            ))
                            .required(true),
                    )
                    .submit_label("Continue with this scope")
                    .on_change(cx.listener(|chat, state: &QuestionnaireState, _, cx| {
                        chat.apply(Action::Answer(state.clone()));
                        cx.notify();
                    }))
                    .render(t, window, cx)
                    .p_4()
                    .rounded(px(Theme::RADIUS_XL))
                    .bg(t.muted.opacity(0.65)),
            );
        } else {
            let complete = run.phase == Phase::Complete;
            let steps = column().children(
                [
                    "Inspect navigation and branch context",
                    "Prepare the change for review",
                    "Check keyboard access and narrow layouts",
                ]
                .into_iter()
                .enumerate()
                .map(|(i, step)| {
                    row()
                        .gap_3()
                        .child(
                            row()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .flex_none()
                                .justify_center()
                                .size(px(20.))
                                .rounded_full()
                                .border_1()
                                .border_color(t.border)
                                .when_else(
                                    complete,
                                    |s| {
                                        s.bg(t.primary.opacity(0.1))
                                            .border_color(t.primary.opacity(0.2))
                                            .child(Icon::CheckRegular.render(12., t.primary))
                                    },
                                    |s| s.child((i + 1).to_string()),
                                ),
                        )
                        .child(step)
                }),
            );
            answer = answer.child(
                Accordion::new("plan")
                    .trigger_padding_y(8.)
                    .item(
                        AccordionItem::new(
                            if complete {
                                "Plan · 3 of 3 complete"
                            } else {
                                "Plan · 3 steps"
                            },
                            steps,
                        )
                        .open(run.plan_open),
                    )
                    .on_toggle(cx.listener(move |chat, _, _, cx| {
                        let open = &mut chat.conversation_mut().runs[index].plan_open;
                        *open = !*open;
                        cx.notify();
                    }))
                    .render(t),
            );
        }
        if run.phase == Phase::Planning {
            answer = answer.child(
                column()
                    .id("plan-skeleton")
                    .aria_label("Preparing plan")
                    .child(Skeleton::relative("planning", 0.8, 12.).render(t))
                    .child(Skeleton::relative("thinking", 0.6, 12.).render(t)),
            );
        }
        if run.approved() || matches!(run.phase, Phase::Approval | Phase::Declined) {
            let (title, state) = match run.phase {
                Phase::Declined => ("Plan declined", "declined"),
                Phase::Approval => ("Approve this plan?", "pending"),
                _ => ("Plan approved", "approved"),
            };
            let description = if run.phase == Phase::Declined {
                "The run ended without executing tools."
            } else {
                "Inspect the selected context and prepare a draft. All actions stay inside this demo."
            };
            let mut approval = column()
                .gap_4()
                .p_4()
                .rounded(px(Theme::RADIUS_XL))
                .bg(if run.phase == Phase::Approval {
                    t.primary.opacity(0.05)
                } else {
                    t.muted.opacity(0.65)
                })
                .child(
                    row()
                        .items_start()
                        .flex_wrap()
                        .justify_between()
                        .child(
                            column()
                                .gap_1()
                                .child(div().font_weight(FontWeight::MEDIUM).child(title))
                                .child(
                                    div()
                                        .text_color(t.muted_foreground)
                                        .text_size(px(12.))
                                        .line_height(px(19.5))
                                        .child(description),
                                ),
                        )
                        .child(Badge::new(state).variant(BadgeVariant::Outline).render(t)),
                );
            if run.phase == Phase::Approval {
                let approve = button("Approve plan")
                    .variant(ButtonVariant::Default)
                    .icon(Icon::CheckRegular)
                    .on_click(click(cx, |chat, _, _| chat.apply(Action::Approve)))
                    .render(t)
                    .pl_3()
                    .debug_selector(|| "approve-plan".into());
                let decline = button("Decline")
                    .on_click(click(cx, |chat, _, _| chat.apply(Action::Decline)))
                    .render(t);
                approval = approval.child(row().child(approve).child(decline));
            }
            answer = answer.child(approval);
        }
        if matches!(
            run.phase,
            Phase::Tools | Phase::Streaming | Phase::Complete | Phase::Error | Phase::Stopped
        ) {
            answer = answer.child(self.tools(index, run, cx));
        }
        if run.phase == Phase::Tools {
            answer = answer.child(
                Progress::new(
                    "progress",
                    run.step as f32 * 100. / request.tool_ids().count().max(1) as f32,
                )
                .label("Tool progress")
                .show_value(true)
                .render(t),
            );
        }
        if matches!(run.phase, Phase::Stopped | Phase::Error) {
            let failed = run.phase == Phase::Error;
            let alert = if failed {
                Alert::new("error", "Tool run interrupted")
                    .variant(AlertVariant::Destructive)
                    .description("The demo tool timed out. Completed steps are preserved.")
            } else {
                Alert::new("stopped", "Response stopped")
                    .description("Your partial response is saved.")
            };
            let retry = if failed {
                button("Retry tool")
                    .icon(Icon::ArrowClockwise)
                    .icon_color(t.destructive.opacity(0.9))
            } else {
                button("Resume response")
            }
            .disabled(index + 1 != self.conversation().runs.len())
            .on_click(click(cx, move |chat, _, _| {
                chat.apply(if failed {
                    Action::Retry
                } else {
                    Action::Resume
                })
            }))
            .render(t)
            .pl_3()
            .text_color(if failed {
                t.destructive.opacity(0.9)
            } else {
                t.muted_foreground
            });
            answer = answer.child(alert.description_action(retry).render(t));
        }
        if !run.output().is_empty() {
            answer = answer.child(
                column().line_height(px(28.)).children(
                    run.output()
                        .split("\n\n")
                        .map(|p| div().child(p.to_owned())),
                ),
            );
        }
        if run.phase == Phase::Streaming {
            answer = answer.child(
                row()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(t.muted_foreground)
                    .child(Spinner::new().size(12.).color(t.muted_foreground).render(t))
                    .child("Writing response…"),
            );
        }
        if run.phase == Phase::Complete {
            let (sources, artifact, actions) = self.results(index, run, window, cx);
            answer = answer.child(sources).child(artifact).footer(actions);
        }
        column()
            .id(("run", index))
            .gap(px(28.))
            .child(user.render(t))
            .child(answer.render(t))
    }

    fn tools(&self, index: usize, run: &Run, cx: &Context<Self>) -> impl IntoElement + use<> {
        let t = self.theme;
        let lines = run.request.tool_ids().enumerate().map(|(step, id)| {
            let (name, input, output) = TOOLS[id];
            let (status, icon, label, result) = if step < run.step {
                (TraceStatus::Done, Icon::CheckCircle, "Done", output)
            } else if step == run.step && run.phase == Phase::Error {
                (
                    TraceStatus::Error,
                    Icon::Code,
                    "Failed",
                    "The demo tool timed out. Retry to continue from this step.",
                )
            } else if step == run.step && run.phase == Phase::Tools {
                (
                    TraceStatus::Running,
                    Icon::Spinner,
                    "Running",
                    "Waiting for this step to run.",
                )
            } else {
                (
                    TraceStatus::Pending,
                    Icon::Code,
                    "Queued",
                    "Waiting for this step to run.",
                )
            };
            let details = column()
                .text_size(px(12.))
                .line_height(px(16.))
                .child(div().font_weight(FontWeight::MEDIUM).child("Input"))
                .child(
                    div()
                        .id(("tool-input", id))
                        .overflow_x_scroll()
                        .whitespace_nowrap()
                        .font_family(if cfg!(target_os = "macos") {
                            "Menlo"
                        } else {
                            "monospace"
                        })
                        .p_3()
                        .rounded_lg()
                        .bg(t.muted)
                        .child(input),
                )
                .child(div().font_weight(FontWeight::MEDIUM).child("Output"))
                .child(result);
            TraceLine::new(name)
                .icon(icon)
                .description(label)
                .status(status)
                .collapsible(
                    run.tool_open[id],
                    details,
                    cx.listener(move |chat, open: &bool, _, cx| {
                        chat.conversation_mut().runs[index].tool_open[id] = *open;
                        cx.notify();
                    }),
                )
        });
        Trace::new("tools")
            .lines(lines)
            .render(t)
            .p_4()
            .bg(t.muted.opacity(0.65))
            .rounded(px(Theme::RADIUS_XL))
            .when(run.request.tool_ids().next().is_none(), |s| {
                s.text_color(t.muted_foreground)
                    .child("Tools are disabled for this response.")
            })
    }

    fn results(
        &self,
        index: usize,
        run: &Run,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Div, Div) {
        let t = self.theme;
        let sources = row()
            .flex_wrap()
            .text_size(px(12.))
            .text_color(t.muted_foreground)
            .child("Sources")
            .children(SOURCES.iter().enumerate().map(|(i, &(name, path, text))| {
                let trigger = Button::new(("source", i), format!("{}. {name}", i + 1))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::ExtraSmall)
                    .on_click(open(cx, Panel::Source(i)))
                    .render(t);
                let body = column()
                    .gap_2()
                    .child(div().font_weight(FontWeight::MEDIUM).child(path))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(t.muted_foreground)
                            .line_height(px(19.5))
                            .child(text),
                    );
                HoverCard::new(("excerpt", index * SOURCES.len() + i), trigger, body)
                    .render(t, window, cx)
            }));
        let artifact = column()
            .gap_0()
            .border_1()
            .border_color(t.border)
            .rounded(px(Theme::RADIUS_XL))
            .overflow_hidden()
            .child(
                row()
                    .gap_3()
                    .p_4()
                    .bg(t.muted.opacity(0.3))
                    .child(Icon::GitDiff.render(20., t.primary))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Navigation change"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(t.muted_foreground)
                                    .child("Proposed artifact · 2 highlighted lines"),
                            ),
                    )
                    .child(
                        button("Review")
                            .on_click(open(cx, Panel::Artifact { run: index, tab: 0 }))
                            .render(t)
                            .debug_selector(|| "review-draft".into())
                            .child(Icon::ArrowSquareOut.render(16., t.foreground)),
                    ),
            )
            .child(div().p_3().child(code(true, t)));
        let actions = row()
            .gap_1()
            .child(
                icon("Copy response", Icon::Copy)
                    .icon_color(t.muted_foreground)
                    .on_click(click(cx, move |chat, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            chat.conversation().runs[index].output().into(),
                        ));
                        chat.notice("Copied to clipboard", ToastKind::Success, cx);
                    }))
                    .render(t)
                    .map(|trigger| {
                        Tooltip::new(("copy-tip", index), trigger, "Copy response")
                            .render(t, window, cx)
                    }),
            )
            .children(
                [
                    ("Helpful response", Icon::ThumbsUp, true),
                    ("Unhelpful response", Icon::ThumbsDown, false),
                ]
                .into_iter()
                .map(|(label, image, positive)| {
                    let selected = run.feedback == Some(positive);
                    icon(label, image)
                        .icon_color(if selected {
                            t.foreground
                        } else {
                            t.muted_foreground
                        })
                        .variant(if selected {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .on_click(click(cx, move |chat, _, _| {
                            chat.conversation_mut().runs[index].feedback =
                                (!selected).then_some(positive)
                        }))
                        .render(t)
                        .aria_toggled(selected.into())
                        .map(|trigger| {
                            Tooltip::new((label, index), trigger, label).render(t, window, cx)
                        })
                }),
            )
            .child(
                icon("Regenerate response", Icon::ArrowClockwise)
                    .icon_color(t.muted_foreground)
                    .disabled(index + 1 != self.conversation().runs.len())
                    .on_click(click(cx, |chat, _, _| chat.apply(Action::Regenerate)))
                    .render(t)
                    .when(index + 1 == self.conversation().runs.len(), |trigger| {
                        Tooltip::new(("regenerate-tip", index), trigger, "Regenerate response")
                            .render(t, window, cx)
                    }),
            );
        let versions = row()
            .gap_0()
            .child(
                icon("Previous response version", Icon::ChevronLeft)
                    .icon_color(t.muted_foreground)
                    .size(ButtonSize::IconExtraSmall)
                    .disabled(run.version == 0)
                    .on_click(click(cx, move |chat, _, _| {
                        chat.conversation_mut().runs[index].version -= 1
                    }))
                    .render(t),
            )
            .child(format!("{}/{}", run.version + 1, run.versions.len()))
            .child(
                icon("Next response version", Icon::ChevronRight)
                    .icon_color(t.muted_foreground)
                    .size(ButtonSize::IconExtraSmall)
                    .disabled(run.version + 1 == run.versions.len())
                    .on_click(click(cx, move |chat, _, _| {
                        chat.conversation_mut().runs[index].version += 1
                    }))
                    .render(t),
            );
        let restore = row()
            .when(run.versions.len() > 1, |s| s.child(versions))
            .child(
                button("Restore checkpoint")
                    .size(ButtonSize::ExtraSmall)
                    .variant(ButtonVariant::Ghost)
                    .disabled(self.conversation().busy())
                    .on_click(open(cx, Panel::Restore(index)))
                    .render(t)
                    .text_color(t.muted_foreground),
            );
        let footer = row()
            .w_full()
            .flex_wrap()
            .justify_between()
            .child(actions)
            .child(restore);
        (sources, artifact, footer)
    }
}
