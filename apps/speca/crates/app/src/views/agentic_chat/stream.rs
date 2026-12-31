use super::{Action, Chat, Phase, ReplyState, ToastKind};
use gpui::Context;

impl Chat {
    pub(super) fn apply(&mut self, action: Action, cx: &mut Context<Self>) {
        if matches!(action, Action::Resume) && !self.can_resume() {
            return;
        }
        self.apply_to(self.active, action, cx);
    }

    fn apply_to(&mut self, index: usize, action: Action, cx: &mut Context<Self>) {
        self.tasks.remove(&index);
        let Some(conversation) = self.history.get_mut(&index) else {
            return;
        };
        let Some(run) = conversation.runs.last_mut() else {
            return;
        };
        let previous = run.phase;
        run.apply(action);
        let changed = run.phase != previous;
        if changed {
            if run.phase == Phase::Complete {
                let unseen =
                    index != self.active || self.workspace.as_ref().unwrap().reply_unseen(cx);
                conversation.reply = if unseen {
                    ReplyState::Unread
                } else {
                    ReplyState::Seen
                };
            }
            self.update_sidebar(cx);
        }
        self.receive_for(index, cx);
        if index == self.active || changed {
            cx.notify();
        }
    }

    pub(super) fn receive_next(&mut self, cx: &mut Context<Self>) {
        self.receive_for(self.active, cx);
    }

    fn receive_for(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.tasks.contains_key(&index) {
            return;
        }
        let Some(run) = self
            .history
            .get_mut(&index)
            .and_then(|conversation| conversation.runs.last_mut())
            .filter(|run| run.phase.running())
        else {
            return;
        };
        let received = run.output().len();
        let Some(stream) = &mut run.stream else {
            return;
        };
        let start = cx.background_executor().now();
        let next = stream.next(run.elapsed, received, cx);
        let task = cx.spawn(async move |chat, cx| {
            let update = next.await;
            _ = chat.update(cx, |chat, cx| {
                let action = match update {
                    Ok(update) => Action::Receive(update, cx.background_executor().now() - start),
                    Err(message) => {
                        chat.notice(message, ToastKind::Error, cx);
                        Action::Stop
                    }
                };
                chat.apply_to(index, action, cx);
            });
        });
        self.tasks.insert(index, task);
    }
}
