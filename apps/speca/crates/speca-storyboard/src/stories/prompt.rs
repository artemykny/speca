use crate::{
    Story,
    previews::{
        Host,
        prompt::{EFFORTS, MODELS},
    },
};
use components::{Attachment, AttachmentFile, Icon, Prompt, PromptAction, PromptMenu};
use gpui::{div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Prompt",
    Icon::ArrowUp,
    "Compose a message and choose a model and reasoning effort.",
    {
        model: choice(&MODELS, 0),
        reasoning_effort: choice(&EFFORTS, 1),
        running: false,
        disabled: false,
        layout: Layout::Composer,
    },
    "Default" => |host, window, cx| {
        let t = host.theme();
        let with_attachment = matches!(layout, Layout::WithAttachment);
        let draft = host.state_with(cx, || {
            if with_attachment {
                "Review the navigation draft.".to_owned()
            } else {
                String::new()
            }
        });
        let prompt = Prompt::new("prompt", draft.read(cx).clone(), MODELS)
            .model(model)
            .effort(EFFORTS, reasoning_effort)
            .running(running)
            .disabled(disabled)
            .on_action(cx.listener(move |host, action: &PromptAction, _, cx| {
                match action {
                    PromptAction::Edit(value) => draft.update(cx, |text, _| text.clone_from(value)),
                    PromptAction::SelectEffort(effort) => {
                        host.set("Reasoning effort", *effort);
                        host.log(format!("Selected {}", EFFORTS[*effort]));
                    }
                    PromptAction::SelectModel(model) => {
                        host.set("Model", *model);
                        host.log(format!("Selected {}", MODELS[*model]));
                    }
                    PromptAction::Attach | PromptAction::Submit | PromptAction::Stop => return,
                }
                cx.notify();
            }));
        let menu = match layout {
            Layout::Composer | Layout::WithAttachment => None,
            Layout::Effort => Some(PromptMenu::Effort),
            Layout::Models => Some(PromptMenu::Models),
        };
        if let Some(menu) = menu {
            return prompt.render_menu(menu, t, window, cx).into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .max_w(px(704.))
            .min_w_0()
            .when(with_attachment, |s| {
                let file = AttachmentFile {
                    name: "navigation.md".into(),
                    size: 4096,
                };
                let chip = file.chip(0).on_remove(|_, _, _| {});
                s.child(
                    Attachment::group("files").child(
                        chip.render(t)
                            .min_h(px(51.))
                            .debug_selector(|| "prompt-attachment".into()),
                    ),
                )
            })
            .child(prompt.render(t, window, cx))
    },
    "With attachment" => props(layout: Layout::WithAttachment),
    "Reasoning effort" => props(layout: Layout::Effort),
    "Model list" => props(layout: Layout::Models),
);

#[derive(Clone, Copy, strum::VariantNames, strum::VariantArray)]
enum Layout {
    Composer,
    #[strum(serialize = "With attachment")]
    WithAttachment,
    #[strum(serialize = "Reasoning effort")]
    Effort,
    #[strum(serialize = "Model list")]
    Models,
}

#[cfg(all(test, debug_assertions))]
mod tests;
