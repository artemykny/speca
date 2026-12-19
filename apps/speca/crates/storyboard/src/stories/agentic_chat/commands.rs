use super::{Action, Chat, Icon, Mode, Panel, Phase, ReplyState};
use crate::stories::left_sidebar::file_name;
use components::{Command, Dialog, SelectOption};
use gpui::{AnyElement, Context, Window};

pub(super) enum Query {
    Summary,
    Dependencies,
}

impl Chat {
    pub(super) fn commands(&self, mode: Mode) -> Vec<(&'static str, Icon, &'static str)> {
        let mut items = Vec::new();
        if self.workspace.as_ref().unwrap().path.is_some() {
            items.extend([
                ("/summarize", Icon::FileText, "Summarize this entity"),
                ("/dependencies", Icon::Layers, "Check dependencies"),
            ]);
        }
        items.push(("/new", Icon::Chat, "Start a new conversation"));
        if self.history.len() > 1 {
            items.push(("/history", Icon::Clock, "Open or restore a conversation"));
        }
        items.push(("/attach", Icon::Paperclip, "Attach files"));
        if self.conversation().busy() {
            items.push(("/stop", Icon::Stop, "Stop this reply"));
        } else if self
            .conversation()
            .runs
            .last()
            .is_some_and(|run| run.phase == Phase::Stopped)
        {
            items.push(("/resume", Icon::ArrowRight, "Resume this reply"));
        }
        if mode != Mode::Popup {
            items.push(("/popup", Icon::Collapse, "Return to popup"));
        }
        if mode != Mode::Tab {
            items.push(("/tab", Icon::ArrowSquareOut, "Open chat in a tab"));
        }
        items
    }

    pub(super) fn run_command(
        &mut self,
        command: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.draft.prompt.clear();
        match command {
            "/summarize" | "/dependencies" => {
                let Some(path) = self.workspace.as_ref().unwrap().path else {
                    return;
                };
                let name = file_name(path);
                let (message, query) = if command == "/summarize" {
                    (format!("Summarize {name}"), Query::Summary)
                } else {
                    (format!("What does {name} depend on?"), Query::Dependencies)
                };
                self.draft.prompt = message;
                self.send_query(query, cx);
            }
            "/new" => {
                self.start_conversation();
                self.update_sidebar(cx);
            }
            "/history" => self.panel = Some(Panel::History),
            "/attach" => self.attach(cx),
            "/stop" => self.apply(Action::Stop, cx),
            "/resume" => self.apply(Action::Resume, cx),
            "/popup" => self.show(Mode::Popup, window, cx),
            "/tab" => self.show(Mode::Tab, window, cx),
            _ => return,
        }
        if let Some(focus) = &self.focus {
            window.focus(focus, cx);
        }
        cx.notify();
    }

    pub(super) fn history_dialog(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (ids, options): (Vec<_>, Vec<_>) = self
            .history
            .iter()
            .rev()
            .filter(|&(&id, _)| id != self.active)
            .map(|(&id, entry)| {
                let option = SelectOption::new(entry.name.clone());
                let option = if entry.archived {
                    option.shortcut("Restore")
                } else if entry.busy() {
                    option.shortcut("Working")
                } else if entry.reply == ReplyState::Unread {
                    option.shortcut("New reply")
                } else {
                    option
                };
                (id, option)
            })
            .unzip();
        let list = Command::new("chat-history", options)
            .placeholder("Search conversations…")
            .on_select(cx.listener(move |chat, index: &usize, window, cx| {
                chat.switch_to(ids[*index]);
                chat.update_sidebar(cx);
                if let Some(focus) = &chat.focus {
                    window.focus(focus, cx);
                }
                cx.notify();
            }))
            .render(self.theme, window, cx);
        Dialog::new("agent-history", "Conversation history")
            .body(list)
            .on_action(cx.listener(|chat, _, _, cx| {
                chat.panel = None;
                cx.notify();
            }))
            .render(self.theme, window, cx)
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::{
        stories::{agentic_chat::STORY, left_sidebar::click},
        tests::focus_story,
    };
    use gpui::{TestAppContext, px, size};
    use std::time::Duration;

    #[gpui::test]
    fn commands_filter_select_and_dismiss_without_submitting_as_text(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1060.), px(750.)));
        cx.run_until_parked();
        let chat = gallery.update(cx, |g, cx| g.story.state::<Chat>(cx));
        click(cx, "prompt-editor");
        cx.simulate_input("/");
        assert!(cx.debug_bounds("slash-summarize").is_some());
        assert!(cx.debug_bounds("slash-expand").is_none());
        assert!(cx.debug_bounds("slash-popup").is_none());
        assert!(cx.debug_bounds("slash-resume").is_none());
        cx.simulate_keystrokes("escape");
        assert!(cx.debug_bounds("agent-popup").is_some());
        assert!(cx.debug_bounds("slash-commands").is_none());
        cx.simulate_input("dep");
        assert!(cx.debug_bounds("slash-dependencies").is_some());
        assert!(cx.debug_bounds("slash-summarize").is_none());
        cx.simulate_keystrokes("enter");
        assert!(cx.debug_bounds("agent-working").is_some());
        cx.simulate_input("/s");
        click(cx, "slash-stop");
        assert!(cx.debug_bounds("agent-resume").is_some());
        cx.simulate_input("/res");
        cx.simulate_keystrokes("tab");
        cx.executor().advance_clock(Duration::from_secs(8));
        cx.run_until_parked();
        chat.read_with(cx, |chat, _| {
            assert!(chat.draft.prompt.is_empty());
            let runs = &chat.conversation().runs;
            assert_eq!(runs.len(), 2);
            assert!(runs[1].output().contains("Checkout"));
            assert!(runs[1].output().contains("depends on"));
        });
    }

    #[gpui::test]
    fn slash_summary_queues_a_follow_up_in_the_running_chat(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1060.), px(750.)));
        cx.run_until_parked();
        let chat = gallery.update(cx, |g, cx| g.story.state::<Chat>(cx));
        click(cx, "prompt-editor");
        cx.simulate_input("Review this screen");
        cx.simulate_keystrokes("enter");
        cx.simulate_input("/sum");
        click(cx, "prompt-send");
        chat.read_with(cx, |chat, _| {
            assert_eq!(chat.history.len(), 1);
            let queued = &chat.conversation().queue[0];
            assert_eq!(queued.prompt, "Summarize Payment form");
            assert_eq!(queued.entity, Some("Design/Payment form"));
        });
    }

    #[gpui::test]
    fn slash_keyboard_selection_and_explicit_new_chat(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        cx.simulate_resize(size(px(1060.), px(750.)));
        cx.run_until_parked();
        let chat = gallery.update(cx, |g, cx| g.story.state::<Chat>(cx));
        click(cx, "prompt-editor");
        cx.simulate_input("/");
        cx.simulate_keystrokes("up enter");
        assert!(cx.debug_bounds("agent-tab").is_some());
        cx.simulate_input("/pop");
        click(cx, "slash-popup");
        assert!(cx.debug_bounds("agent-popup").is_some());
        cx.simulate_input("/new");
        cx.simulate_keystrokes("enter");
        cx.simulate_input("/tmp/example");
        assert!(cx.debug_bounds("slash-commands").is_none());
        chat.read_with(cx, |chat, _| {
            assert_eq!(chat.history.len(), 2);
            assert!(chat.conversation().runs.is_empty());
            assert_eq!(chat.draft.prompt, "/tmp/example");
        });
    }
}
