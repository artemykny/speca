use super::Host;
use crate::{EFFORTS, MODELS};
use components::{
    Attachment, AttachmentFile, Button, ButtonSize, ButtonVariant, Icon, Prompt, PromptAction,
    pick_files,
};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

#[derive(Default)]
pub struct Draft {
    pub text: String,
    pub files: Vec<AttachmentFile>,
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let state = host.state::<Draft>(cx);
    let draft = state.read(cx);
    let disabled = host.enabled("Disabled");
    let running = host.enabled("Running");
    let effort = host.value("Reasoning effort");
    let model = host.value("Model");
    let files =
        Attachment::group("files")
            .flex_wrap()
            .children(draft.files.iter().enumerate().map(|(i, file)| {
                let mut chip = file.chip(i);
                if disabled {
                    chip = chip.action(
                        Button::new("remove", format!("Remove {}", file.name))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconExtraSmall)
                            .icon(Icon::Close)
                            .disabled(true)
                            .render(host.theme()),
                    );
                } else {
                    chip = chip.on_remove(cx.listener(move |host, _, _, cx| {
                        let name = host
                            .state::<Draft>(cx)
                            .update(cx, |d, _| d.files.remove(i).name);
                        host.log(format!("Removed {name}"));
                        cx.notify();
                    }));
                }
                chip.render(host.theme()).min_h(px(51.))
            }));
    let has_files = !draft.files.is_empty();
    let prompt = Prompt::new("prompt", draft.text.clone(), MODELS)
        .model(model)
        .effort(EFFORTS, effort)
        .running(running)
        .disabled(disabled)
        .on_action(cx.listener(move |host, action: &PromptAction, _, cx| {
            match action {
                PromptAction::Edit(value) => state.update(cx, |d, _| d.text.clone_from(value)),
                PromptAction::SelectEffort(effort) => {
                    host.set("Reasoning effort", *effort);
                    host.log(format!("Selected {}", EFFORTS[*effort]));
                }
                PromptAction::SelectModel(model) => {
                    host.set("Model", *model);
                    host.log(format!("Selected {}", MODELS[*model]));
                }
                PromptAction::Attach => {
                    let draft = state.clone();
                    pick_files(cx, move |host, result, cx| {
                        if host.state::<Draft>(cx) != draft {
                            return;
                        }
                        match result {
                            Ok(files) => {
                                let suffix = if files.len() == 1 { "" } else { "s" };
                                host.log(format!("Attached {} file{suffix}", files.len()));
                                draft.update(cx, |d, _| d.files.extend(files));
                            }
                            Err(error) => host.log(error),
                        }
                    })
                }
                PromptAction::Submit => {
                    let draft = state.update(cx, |draft, _| std::mem::take(draft));
                    let verb = if running { "Queued" } else { "Sent" };
                    host.log(format!(
                        "{verb} · {} · {} · {}",
                        MODELS[model],
                        EFFORTS[effort],
                        draft.text.trim()
                    ));
                }
                PromptAction::Stop => {
                    host.set("Running", 0);
                    host.log("Stopped");
                }
            }
            cx.notify();
        }));
    div()
        .flex()
        .flex_col()
        .gap_3()
        .w_full()
        .max_w(px(704.))
        .min_w_0()
        .when(has_files, |s| s.child(files))
        .child(prompt.render(host.theme(), window, cx))
        .into_any_element()
}
