use super::Host;
use components::{Attachment, AttachmentFile, Prompt, PromptAction, PromptMenu};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub const MODELS: [&str; 3] = ["GPT-6.3 Astra", "GPT-5.4 mini", "GPT-5.3-Codex"];
pub const EFFORTS: [&str; 4] = ["Low", "Medium", "High", "Ultra"];

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let disabled = host.enabled("Disabled");
    let draft = host.state_with(cx, || {
        if host.case() == 1 {
            "Review the navigation draft.".to_owned()
        } else {
            String::new()
        }
    });
    let prompt = Prompt::new("prompt", draft.read(cx).clone(), MODELS)
        .model(host.value("Model"))
        .effort(EFFORTS, host.value("Reasoning effort"))
        .running(host.enabled("Running"))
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
    let menu = match host.case() {
        2 => Some(PromptMenu::Effort),
        3 => Some(PromptMenu::Models),
        _ => None,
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
        .when(host.case() == 1, |s| {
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
        .into_any_element()
}
