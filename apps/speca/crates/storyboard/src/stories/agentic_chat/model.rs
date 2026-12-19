use std::{collections::VecDeque, time::Duration};

use super::File;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Phase {
    Working,
    Streaming,
    Complete,
    Stopped,
}

impl Phase {
    pub(super) fn status(self) -> &'static str {
        match self {
            Self::Working => "Working",
            Self::Streaming => "Writing response",
            Self::Complete => "Complete",
            Self::Stopped => "Stopped",
        }
    }

    pub(super) fn running(self) -> bool {
        matches!(self, Self::Working | Self::Streaming)
    }
}

pub(super) struct Request {
    pub prompt: String,
    pub files: Vec<File>,
    pub model: usize,
    pub effort: usize,
    // Snapshot the selected entity at send time, even for queued follow-ups.
    pub entity: Option<&'static str>,
    pub preview_reply: String,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            prompt: String::new(),
            files: Vec::new(),
            model: 0,
            effort: 1,
            entity: None,
            preview_reply: String::new(),
        }
    }
}

pub(super) struct Run {
    pub request: Request,
    pub phase: Phase,
    pub elapsed: Duration,
    stream_after: Duration,
    visible: usize,
}

pub(super) enum Action {
    Stop,
    Resume,
    Tick(Duration),
}

impl Run {
    fn new(request: Request) -> Self {
        Self {
            stream_after: Duration::from_secs(request.effort as u64 + 2),
            request,
            phase: Phase::Working,
            elapsed: Duration::ZERO,
            visible: 0,
        }
    }

    pub(super) fn output(&self) -> &str {
        &self.request.preview_reply[..self.visible]
    }

    pub(super) fn delay(&self) -> Duration {
        if self.phase == Phase::Streaming {
            Duration::from_millis(if self.request.effort == 0 { 20 } else { 45 })
        } else {
            Duration::from_secs(1)
        }
    }

    fn progress(&self) -> Phase {
        if self.elapsed < self.stream_after {
            Phase::Working
        } else if self.visible == self.request.preview_reply.len() {
            Phase::Complete
        } else {
            Phase::Streaming
        }
    }

    pub(super) fn apply(&mut self, action: Action) {
        match action {
            Action::Stop if self.phase.running() => self.phase = Phase::Stopped,
            Action::Resume if self.phase == Phase::Stopped => self.phase = self.progress(),
            Action::Tick(elapsed) if self.phase.running() => {
                self.elapsed += elapsed;
                if self.phase == Phase::Streaming {
                    let rest = &self.request.preview_reply[self.visible..];
                    self.visible += rest.char_indices().nth(24).map_or(rest.len(), |(i, _)| i);
                }
                self.phase = self.progress();
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ReplyState {
    Hidden,
    Unread,
    Seen,
}

pub(super) struct Conversation {
    pub reply: ReplyState,
    pub archived: bool,
    pub name: String,
    pub runs: Vec<Run>,
    pub queue: VecDeque<Request>,
    draft_prompt: String,
    pub draft_files: Vec<File>,
}

impl Conversation {
    pub(super) fn new(name: String) -> Self {
        Self {
            name,
            reply: ReplyState::Hidden,
            archived: false,
            runs: Vec::new(),
            queue: VecDeque::new(),
            draft_prompt: String::new(),
            draft_files: Vec::new(),
        }
    }

    pub(super) fn sample(title: &str, request: Request, working: bool) -> Self {
        let mut conversation = Self::new(title.into());
        let mut run = Run::new(request);
        if working {
            // Leave time to inspect the Working case before the preview finishes.
            run.stream_after = Duration::from_secs(30);
        } else {
            run.phase = Phase::Complete;
            run.visible = run.request.preview_reply.len();
            run.elapsed = Duration::from_secs(4);
        }
        conversation.runs.push(run);
        conversation
    }

    pub(super) fn busy(&self) -> bool {
        self.runs.last().is_some_and(|run| run.phase.running())
    }

    // The composer owns the active draft. Model and effort stay with the composer.
    pub(super) fn swap_draft(&mut self, composer: &mut Request) {
        std::mem::swap(&mut self.draft_prompt, &mut composer.prompt);
        std::mem::swap(&mut self.draft_files, &mut composer.files);
    }

    pub(super) fn send(&mut self, request: Request) {
        if self.busy() {
            self.queue.push_back(request);
        } else {
            self.runs.push(Run::new(request));
        }
    }

    pub(super) fn complete(&self) -> bool {
        self.last_run_complete() && self.queue.is_empty()
    }

    pub(super) fn last_run_complete(&self) -> bool {
        self.runs
            .last()
            .is_some_and(|run| run.phase == Phase::Complete)
    }

    pub(super) fn send_queued(&mut self) {
        if self.last_run_complete()
            && let Some(request) = self.queue.pop_front()
        {
            self.send(request);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopped_stream_keeps_its_place_and_queued_context() {
        let mut conversation = Conversation::new("Review".into());
        let reply = "Review the 🌍 change — 東京 is in the second chunk";
        conversation.send(Request {
            preview_reply: reply.into(),
            ..Request::default()
        });
        conversation.send(Request {
            prompt: "What changed?".into(),
            preview_reply: "A new receipt".into(),
            ..Request::default()
        });
        let run = &mut conversation.runs[0];
        run.apply(Action::Tick(Duration::from_secs(3)));
        run.apply(Action::Tick(run.delay()));
        let partial = run.output().to_owned();
        assert_eq!(partial.chars().count(), 24);
        run.apply(Action::Stop);
        assert!(!conversation.complete());
        conversation.send_queued();
        assert_eq!(conversation.queue.len(), 1);
        let run = &mut conversation.runs[0];
        run.apply(Action::Tick(Duration::from_secs(8)));
        assert_eq!(run.output(), partial);
        run.apply(Action::Resume);
        run.apply(Action::Tick(run.delay()));
        assert_eq!(run.output(), reply);
        assert_eq!(run.phase, Phase::Complete);
        assert!(!conversation.complete());
        conversation.send_queued();
        assert!(conversation.queue.is_empty());
        assert_eq!(conversation.runs[1].request.preview_reply, "A new receipt");
    }
}
