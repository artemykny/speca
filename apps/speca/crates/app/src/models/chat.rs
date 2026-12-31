use std::{collections::VecDeque, time::Duration};

use crate::prompt::{ResponseStream, Update};
use components::AttachmentFile;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Working,
    Streaming,
    Complete,
    Stopped,
    Interrupted,
}

impl Phase {
    pub(crate) fn status(self) -> &'static str {
        match self {
            Self::Working => "Working",
            Self::Streaming => "Writing response",
            Self::Complete => "Complete",
            Self::Stopped => "Stopped",
            Self::Interrupted => "Interrupted",
        }
    }

    pub(crate) fn running(self) -> bool {
        matches!(self, Self::Working | Self::Streaming)
    }

    pub(crate) fn resumable(self) -> bool {
        matches!(self, Self::Stopped | Self::Interrupted)
    }
}

#[derive(Clone, Copy, Default)]
pub enum Query {
    #[default]
    Message,
    Summary,
    Dependencies,
}

#[derive(Default)]
pub struct Request {
    pub prompt: String,
    pub files: Vec<AttachmentFile>,
    pub model: usize,
    pub effort: usize,
    pub entity: Option<&'static str>,
    pub query: Query,
}

pub struct Run {
    pub request: Request,
    pub phase: Phase,
    pub elapsed: Duration,
    output: String,
    pub(crate) stream: Option<Box<dyn ResponseStream>>,
}

pub(crate) enum Action {
    Stop,
    Resume,
    Receive(Update, Duration),
}

impl Run {
    pub fn new(request: Request, stream: Box<dyn ResponseStream>) -> Self {
        Self {
            request,
            phase: Phase::Working,
            elapsed: Duration::ZERO,
            output: String::new(),
            stream: Some(stream),
        }
    }

    pub fn completed(request: Request, output: String, elapsed: Duration) -> Self {
        Self {
            request,
            phase: Phase::Complete,
            elapsed,
            output,
            stream: None,
        }
    }

    /// Restore the reply shown at shutdown. The stream continues from this
    /// output's byte offset only when the user resumes the session.
    pub fn interrupted(
        request: Request,
        output: String,
        elapsed: Duration,
        stream: Box<dyn ResponseStream>,
    ) -> Self {
        Self {
            request,
            phase: Phase::Interrupted,
            elapsed,
            output,
            stream: Some(stream),
        }
    }

    pub fn output(&self) -> &str {
        &self.output
    }

    pub(crate) fn apply(&mut self, action: Action) {
        match action {
            Action::Stop if self.phase.running() => self.phase = Phase::Stopped,
            Action::Resume if self.phase.resumable() => {
                self.phase = if self.output.is_empty() {
                    Phase::Working
                } else {
                    Phase::Streaming
                };
            }
            Action::Receive(update, elapsed) if self.phase.running() => {
                self.elapsed += elapsed;
                match update {
                    Update::Working => {}
                    Update::Chunk(chunk) => {
                        self.output.push_str(&chunk);
                        self.phase = Phase::Streaming;
                    }
                    Update::Complete(chunk) => {
                        self.output.push_str(&chunk);
                        self.phase = Phase::Complete;
                        self.stream = None;
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReplyState {
    Hidden,
    Unread,
    Seen,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AgentRole {
    Explorer,
    Refresher,
}

pub struct Conversation {
    pub role: AgentRole,
    pub reply: ReplyState,
    pub archived: bool,
    pub name: String,
    pub runs: Vec<Run>,
    pub queue: VecDeque<Run>,
    draft_prompt: String,
    pub draft_files: Vec<AttachmentFile>,
}

impl Conversation {
    pub fn new(name: String) -> Self {
        Self {
            name,
            role: AgentRole::Explorer,
            reply: ReplyState::Hidden,
            archived: false,
            runs: Vec::new(),
            queue: VecDeque::new(),
            draft_prompt: String::new(),
            draft_files: Vec::new(),
        }
    }

    pub fn busy(&self) -> bool {
        self.runs.last().is_some_and(|run| run.phase.running())
    }

    pub(crate) fn resumable(&self) -> bool {
        self.runs.last().is_some_and(|run| run.phase.resumable())
    }

    // Keep an interrupted reply last so it can still be resumed after a follow-up.
    pub(crate) fn queues_follow_ups(&self) -> bool {
        self.runs
            .last()
            .is_some_and(|run| run.phase.running() || run.phase == Phase::Interrupted)
    }

    // The composer owns the active draft. Model and effort stay with the composer.
    pub(crate) fn swap_draft(&mut self, composer: &mut Request) {
        std::mem::swap(&mut self.draft_prompt, &mut composer.prompt);
        std::mem::swap(&mut self.draft_files, &mut composer.files);
    }

    pub(crate) fn send(&mut self, run: Run) {
        if self.queues_follow_ups() {
            self.queue.push_back(run);
        } else {
            self.runs.push(run);
        }
    }

    pub fn complete(&self) -> bool {
        self.last_run_complete() && self.queue.is_empty()
    }

    pub(crate) fn last_run_complete(&self) -> bool {
        self.runs
            .last()
            .is_some_and(|run| run.phase == Phase::Complete)
    }

    pub(crate) fn send_queued(&mut self) {
        if self.last_run_complete()
            && let Some(run) = self.queue.pop_front()
        {
            self.send(run);
        }
    }
}

#[cfg(test)]
mod tests;
