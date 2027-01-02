use super::{Action, Chat, Icon, Mode, Panel, Query, ReplyState};
use components::{Command, Dialog, SelectOption};
use gpui::{AnyElement, Context, Window};

pub type CommandItem = (&'static str, Icon, &'static str);

pub const SUMMARIZE: CommandItem = ("/summarize", Icon::FileText, "Summarize this entity");
pub const DEPENDENCIES: CommandItem = ("/dependencies", Icon::Layers, "Check dependencies");
pub const NEW: CommandItem = ("/new", Icon::Chat, "Start a new conversation");
pub const ATTACH: CommandItem = ("/attach", Icon::Paperclip, "Attach files");
pub const TAB: CommandItem = ("/tab", Icon::ArrowSquareOut, "Open chat in a tab");

impl Chat {
    pub(super) fn commands(&self, mode: Mode) -> Vec<CommandItem> {
        let mut items = Vec::new();
        if self.workspace.as_ref().unwrap().path.is_some() {
            items.extend([SUMMARIZE, DEPENDENCIES]);
        }
        items.push(NEW);
        if self.history.len() > 1 {
            items.push(("/history", Icon::Clock, "Open or restore a conversation"));
        }
        items.push(ATTACH);
        if self.conversation().busy() {
            items.push(("/stop", Icon::Stop, "Stop this reply"));
        } else if self.can_resume() {
            items.push(("/resume", Icon::ArrowRight, "Resume this reply"));
        }
        if mode != Mode::Popup {
            items.push(("/popup", Icon::Collapse, "Return to popup"));
        }
        if mode != Mode::Tab {
            items.push(TAB);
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
                let workspace = self.workspace.as_ref().unwrap();
                let Some(path) = workspace.path else {
                    return;
                };
                let name = workspace.catalog.label(path);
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
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn history_dialog(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let branch = &self.workspace.as_ref().unwrap().branch_name;
        let (ids, options): (Vec<_>, Vec<_>) = self
            .history
            .iter()
            .rev()
            .filter(|&(&id, _)| id != self.active)
            .map(|(&id, entry)| {
                let option = SelectOption::new(entry.name.clone()).group(branch.clone());
                let option = if entry.archived {
                    option.shortcut("Restore")
                } else if entry.busy() {
                    option.shortcut("Working")
                } else if let Some(run) = entry.runs.last().filter(|run| run.phase.resumable()) {
                    option.shortcut(run.phase.status())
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
                window.focus(&chat.focus, cx);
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
