use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{
    Attachment, AttachmentSize, Button, ButtonSize, ButtonVariant, Icon, Prompt, PromptAction,
};
use gpui::{AnyElement, Context, PathPromptOptions, Window, div, prelude::*, px};

pub(super) const MODELS: [&str; 3] = ["GPT-6.3 Astra", "GPT-5.4 mini", "GPT-5.3-Codex"];
pub(super) const EFFORTS: [&str; 4] = ["Low", "Medium", "High", "Ultra"];

pub(super) const STORY: Story = Story::component(
    "Prompt",
    Icon::ArrowUp,
    "Compose a message and choose a model and reasoning effort.",
    render,
)
.controls(&[
    Control::Choice("Model", &MODELS, 0),
    Control::Choice("Reasoning effort", &EFFORTS, 1),
    Control::Toggle("Running", false),
    Control::Toggle("Disabled", false),
]);

#[derive(Clone)]
pub(super) struct File {
    pub name: String,
    pub size: u64,
}

impl File {
    pub fn chip(&self, index: usize) -> Attachment {
        Attachment::new(index, self.name.clone())
            .size(AttachmentSize::Small)
            .icon(Icon::FileText)
            .max_content_width(160.)
            .description(format!("{} KB", (self.size as f64 / 1024.).round().max(1.)))
    }
}

pub(super) fn pick_files<T: 'static>(
    cx: &mut Context<T>,
    finish: impl FnOnce(&mut T, Result<Vec<File>, &'static str>, &mut Context<T>) + 'static,
) {
    let paths = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: true,
        prompt: Some("Attach".into()),
    });
    cx.spawn(async move |view, cx| {
        let result = match paths.await {
            Ok(Ok(None)) => return,
            Ok(Ok(Some(paths))) => {
                cx.background_executor()
                    .spawn(async move {
                        paths
                            .into_iter()
                            .map(|path| {
                                let name = path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .into_owned();
                                let size = path
                                    .metadata()
                                    .map_err(|_| "Could not read the file metadata")?
                                    .len();
                                Ok(File { name, size })
                            })
                            .collect()
                    })
                    .await
            }
            _ => Err("Could not open the file picker"),
        };
        _ = view.update(cx, |view, cx| {
            finish(view, result, cx);
            cx.notify();
        });
    })
    .detach();
}

#[derive(Default)]
struct Draft {
    text: String,
    files: Vec<File>,
}

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let state = gallery.story.state::<Draft>(cx);
    let draft = state.read(cx);
    let disabled = gallery.story.enabled("Disabled");
    let running = gallery.story.enabled("Running");
    let effort = gallery.story.value("Reasoning effort");
    let model = gallery.story.value("Model");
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
                            .render(gallery.theme),
                    );
                } else {
                    chip = chip.on_remove(cx.listener(move |gallery, _, _, cx| {
                        let name = gallery
                            .story
                            .state::<Draft>(cx)
                            .update(cx, |d, _| d.files.remove(i).name);
                        gallery.story.log(format!("Removed {name}"));
                        cx.notify();
                    }));
                }
                chip.render(gallery.theme).min_h(px(51.))
            }));
    let has_files = !draft.files.is_empty();
    let prompt = Prompt::new("prompt", draft.text.clone(), MODELS)
        .model(model)
        .effort(EFFORTS, effort)
        .running(running)
        .disabled(disabled)
        .on_action(cx.listener(move |gallery, action: &PromptAction, _, cx| {
            match action {
                PromptAction::Edit(value) => state.update(cx, |d, _| d.text.clone_from(value)),
                PromptAction::SelectEffort(effort) => {
                    gallery.story.set("Reasoning effort", *effort);
                    gallery.story.log(format!("Selected {}", EFFORTS[*effort]));
                }
                PromptAction::SelectModel(model) => {
                    gallery.story.set("Model", *model);
                    gallery.story.log(format!("Selected {}", MODELS[*model]));
                }
                PromptAction::Attach => {
                    let draft = state.clone();
                    pick_files(cx, move |gallery, result, cx| {
                        if gallery.story.state::<Draft>(cx) != draft {
                            return;
                        }
                        match result {
                            Ok(files) => {
                                let suffix = if files.len() == 1 { "" } else { "s" };
                                gallery
                                    .story
                                    .log(format!("Attached {} file{suffix}", files.len()));
                                draft.update(cx, |d, _| d.files.extend(files));
                            }
                            Err(error) => gallery.story.log(error),
                        }
                    })
                }
                PromptAction::Submit => {
                    let draft = state.update(cx, |draft, _| std::mem::take(draft));
                    let verb = if running { "Queued" } else { "Sent" };
                    gallery.story.log(format!(
                        "{verb} · {} · {} · {}",
                        MODELS[model],
                        EFFORTS[effort],
                        draft.text.trim()
                    ));
                }
                PromptAction::Stop => {
                    gallery.story.set("Running", 0);
                    gallery.story.log("Stopped");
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
        .child(prompt.render(gallery.theme, window, cx))
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, size};

    fn click(cx: &mut VisualTestContext, name: &'static str) {
        let bounds = cx
            .debug_bounds(name)
            .unwrap_or_else(|| panic!("missing {name}"));
        cx.simulate_click(bounds.center(), Modifiers::none());
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }

    #[gpui::test]
    fn model_and_effort_are_independent(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Prompt");
        let trigger = cx.debug_bounds("prompt-model").unwrap();
        click(cx, "prompt-model");
        let popup = cx.debug_bounds("popover").unwrap();
        assert_eq!(popup.left(), trigger.left());
        assert_eq!(popup.bottom() + px(4.), trigger.top());
        assert_eq!(popup.size, size(px(254.), px(94.)));
        let track = cx.debug_bounds("prompt-effort").unwrap();
        assert_eq!(track.size, size(px(230.), px(24.)));
        let thumb = cx.debug_bounds("effort-thumb").unwrap();
        assert_eq!(thumb.size, size(px(28.), px(28.)));
        let end = point(track.right(), track.center().y);
        cx.simulate_mouse_down(thumb.center(), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.story.value("Model"), 0);
            assert_eq!(g.story.value("Reasoning effort"), 3);
        });
        click(cx, "choose-model");
        assert_eq!(
            cx.debug_bounds("popover").unwrap().size,
            size(px(254.), px(120.))
        );
        click(cx, "prompt-model-1");
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.story.value("Model"), 1);
            assert_eq!(g.story.value("Reasoning effort"), 3);
        });
        click(cx, "effort-low");
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Reasoning effort"), 0));
        click(cx, "effort-reset");
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.story.value("Model"), 0);
            assert_eq!(g.story.value("Reasoning effort"), 1);
        });
        click(cx, "choose-model");
        click(cx, "prompt-editor");
        assert!(cx.debug_bounds("popover").is_none());
        click(cx, "prompt-model");
        assert!(cx.debug_bounds("prompt-effort").is_some());
    }

    #[gpui::test]
    fn keyboard_changes_effort_selects_a_model_and_returns_to_the_trigger(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Prompt");
        let enter = |cx: &mut VisualTestContext| {
            cx.simulate_keystrokes("enter");
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
            });
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        };
        enter(cx);
        cx.simulate_keystrokes("end left");
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Reasoning effort"), 2));
        cx.simulate_keystrokes("shift-tab shift-tab");
        enter(cx);
        assert!(cx.debug_bounds("model-back").is_some());
        cx.simulate_keystrokes("down");
        enter(cx);
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Model"), 1));
        enter(cx);
        cx.simulate_keystrokes("escape");
        assert!(cx.debug_bounds("choose-model").is_some());
        cx.simulate_keystrokes("escape");
        assert!(cx.debug_bounds("popover").is_none());
        enter(cx);
        assert!(cx.debug_bounds("prompt-effort").is_some());
    }

    #[gpui::test]
    fn submit_stop_disable_and_reset(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Prompt");
        click(cx, "prompt-editor");
        cx.simulate_input("   ");
        cx.simulate_keystrokes("enter");
        click(cx, "prompt-send");
        gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
        click(cx, "prompt-editor");
        cx.simulate_input("Check");
        cx.simulate_keystrokes("shift-enter");
        cx.simulate_input("navigation");
        click(cx, "prompt-model");
        cx.simulate_keystrokes("right escape");
        click(cx, "prompt-send");
        gallery.update(cx, |g, cx| {
            assert_eq!(
                g.story.actions[0],
                "Sent · GPT-6.3 Astra · High · Check\nnavigation"
            );
            assert!(g.story.state::<Draft>(cx).read(cx).text.is_empty());
            g.story.set("Running", 1);
            cx.notify();
        });
        click(cx, "prompt-editor");
        cx.simulate_input("More");
        cx.simulate_keystrokes("enter");
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.story.actions[0], "Queued · GPT-6.3 Astra · High · More")
        });
        click(cx, "prompt-stop");
        gallery.update(cx, |g, cx| {
            assert!(!g.story.enabled("Running"));
            g.story.set("Disabled", 1);
            cx.notify();
        });
        for name in ["prompt-model", "prompt-attach", "prompt-send"] {
            click(cx, name);
        }
        assert!(!cx.did_prompt_for_paths());
        assert!(cx.debug_bounds("popover").is_none());
        gallery.update(cx, |g, cx| {
            assert_eq!(g.story.value("Reasoning effort"), 2);
            assert_eq!(g.story.actions.len(), 4);
            g.story = crate::catalog::StoryState::new(&STORY, 0);
            cx.notify();
        });
        click(cx, "prompt-model");
        assert!(cx.debug_bounds("popover").is_some());
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Reasoning effort"), 1));
    }

    #[gpui::test]
    fn editor_grows_to_six_lines_before_scrolling(cx: &mut TestAppContext) {
        let (_, cx) = crate::tests::focus_story(cx, "Prompt");
        click(cx, "prompt-editor");
        let initial = cx.debug_bounds("prompt-editor").unwrap();
        assert_eq!(initial.size.height, px(80.));
        cx.simulate_input("one\ntwo\nthree\nfour\nfive\nsix\nseven");
        assert_eq!(
            cx.debug_bounds("prompt-editor").unwrap().size.height,
            px(144.)
        );
        cx.simulate_keystrokes("enter");
        assert_eq!(cx.debug_bounds("prompt-editor").unwrap(), initial);
    }

    #[gpui::test]
    fn attachments_can_be_cancelled_added_and_removed(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Prompt");
        click(cx, "prompt-attach");
        cx.simulate_path_prompt_response(|_| None);
        cx.run_until_parked();
        gallery.read_with(cx, |g, _| assert!(g.story.actions.is_empty()));
        click(cx, "prompt-attach");
        cx.simulate_path_prompt_response(|options| {
            assert!(options.multiple && options.files && !options.directories);
            Some(vec![
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
            ])
        });
        cx.run_until_parked();
        let draft = gallery.update(cx, |g, cx| g.story.state::<Draft>(cx));
        draft.read_with(cx, |d, _| assert_eq!(d.files[0].name, "Cargo.toml"));
        click(cx, "prompt-editor");
        cx.simulate_keystrokes("shift-tab enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        draft.read_with(cx, |d, _| assert!(d.files.is_empty()));
    }
}
