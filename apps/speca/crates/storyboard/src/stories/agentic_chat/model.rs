use std::{collections::VecDeque, time::Duration};

use super::{EFFORTS, File, MODELS};
use components::QuestionnaireState;
use serde_json::json;

pub(super) const PROMPT: &str =
    "Review the workspace navigation and prepare a change that keeps the active branch visible.";
pub(super) const SCOPE: &str = "Navigation and branch switching";
pub(super) const TOOLS: [(&str, &str, &str); 3] = [
    (
        "Search workspace",
        r#"{ "query": "active branch navigation" }"#,
        "Found navigation.md, branch-switcher.tsx, and navigation.test.tsx.",
    ),
    (
        "Read files",
        r#"{ "paths": ["navigation.md", "branch-switcher.tsx"] }"#,
        "The branch label uses the default branch. The change should use the active branch.",
    ),
    (
        "Run checks",
        r#"{ "checks": ["branch visibility", "keyboard", "mobile"] }"#,
        "3 simulated checks passed. No workspace files were changed.",
    ),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Phase {
    Clarification,
    Planning,
    Approval,
    Tools,
    Streaming,
    Complete,
    Stopped,
    Error,
    Declined,
}

impl Phase {
    pub(super) fn status(self) -> &'static str {
        match self {
            Self::Clarification => "Needs your input",
            Self::Planning => "Preparing a plan",
            Self::Approval => "Awaiting approval",
            Self::Tools => "Working",
            Self::Streaming => "Writing response",
            Self::Complete => "Complete",
            Self::Stopped => "Stopped",
            Self::Error => "Tool failed",
            Self::Declined => "Declined",
        }
    }

    pub(super) fn running(self) -> bool {
        matches!(self, Self::Planning | Self::Tools | Self::Streaming)
    }

    fn busy(self) -> bool {
        self.running() || matches!(self, Self::Approval | Self::Clarification)
    }
}

#[derive(Clone)]
pub(super) struct Request {
    pub prompt: String,
    pub files: Vec<File>,
    pub model: usize,
    pub effort: usize,
    pub require_approval: bool,
    pub tools: [bool; TOOLS.len()],
    pub clarify: bool,
    pub fail: bool,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            prompt: String::new(),
            files: Vec::new(),
            model: 0,
            effort: 1,
            require_approval: true,
            tools: [true; TOOLS.len()],
            clarify: false,
            fail: false,
        }
    }
}

impl Request {
    pub(super) fn tool_ids(&self) -> impl Iterator<Item = usize> + '_ {
        self.tools
            .iter()
            .enumerate()
            .filter_map(|(i, enabled)| enabled.then_some(i))
    }
}

pub(super) struct Run {
    pub request: Request,
    pub phase: Phase,
    pub scope: String,
    pub step: usize,
    pub versions: Vec<String>,
    pub version: usize,
    pub feedback: Option<bool>,
    pub applied: bool,
    pub plan_open: bool,
    pub tool_open: [bool; TOOLS.len()],
    pub answers: QuestionnaireState,
    resume: Option<Phase>,
    partial: String,
    failed: bool,
}

pub(super) enum Action {
    Answer(QuestionnaireState),
    Approve,
    Decline,
    Stop,
    Resume,
    Retry,
    Regenerate,
    Tick,
}

impl Run {
    fn new(request: Request) -> Self {
        Self {
            phase: if request.clarify {
                Phase::Clarification
            } else {
                Phase::Planning
            },
            request,
            scope: SCOPE.into(),
            step: 0,
            versions: Vec::new(),
            version: 0,
            feedback: None,
            applied: false,
            plan_open: false,
            tool_open: [false; TOOLS.len()],
            answers: QuestionnaireState::default(),
            resume: None,
            partial: String::new(),
            failed: false,
        }
    }

    pub(super) fn output(&self) -> &str {
        if self.phase == Phase::Complete {
            &self.versions[self.version]
        } else {
            &self.partial
        }
    }

    pub(super) fn approved(&self) -> bool {
        self.request.require_approval
            && matches!(
                self.resume.unwrap_or(self.phase),
                Phase::Tools | Phase::Error | Phase::Streaming | Phase::Complete
            )
    }

    fn response(&self) -> String {
        let detail = if self.versions.is_empty() {
            "The active branch stays visible above the entity tree, with a labeled control for switching branches."
        } else {
            "This revision makes the branch control’s keyboard behavior explicit."
        };
        let checks = if self.request.tools[2] {
            "The simulated checks cover branch visibility, keyboard focus, and narrow layouts."
        } else {
            "Automated checks were not requested."
        };
        format!(
            "I prepared a demo change for “{}”. {detail}\n\nScope: {}. {checks} Review the proposed code and source excerpts below before applying the draft.",
            self.request.prompt, self.scope
        )
    }

    pub(super) fn delay(&self) -> Duration {
        let ms = match (self.phase, self.request.effort) {
            (Phase::Streaming, 0) => 20,
            (Phase::Streaming, _) => 45,
            (_, 2..) => 1400,
            _ => 850,
        };
        Duration::from_millis(ms)
    }

    pub(super) fn apply(&mut self, action: Action) {
        use Phase::*;
        match (self.phase, action) {
            (Clarification, Action::Answer(state)) => {
                if state.submitted() {
                    self.scope = state.value("scope").into();
                    self.phase = Planning;
                }
                self.answers = state;
            }
            (Planning, Action::Tick) => {
                self.plan_open = self.request.require_approval;
                self.phase = if self.request.require_approval {
                    Approval
                } else {
                    Tools
                };
            }
            (Approval, Action::Approve) => self.phase = Tools,
            (Approval, Action::Decline) => self.phase = Declined,
            (phase, Action::Stop) if phase.running() => {
                self.resume = Some(phase);
                self.phase = Stopped;
            }
            (Stopped, Action::Resume) => self.phase = self.resume.take().unwrap_or(Planning),
            (Error, Action::Retry) => self.phase = Tools,
            (Tools, Action::Tick) => {
                let count = self.request.tool_ids().count();
                if self.request.fail && !self.failed && count > 0 {
                    self.failed = true;
                    self.phase = Error;
                } else {
                    self.step = (self.step + 1).min(count);
                    if self.step == count {
                        self.phase = Streaming;
                    }
                }
            }
            (Streaming, Action::Tick) => {
                let response = self.response();
                self.partial
                    .extend(response[self.partial.len()..].chars().take(24));
                if self.partial.len() == response.len() {
                    self.version = self.versions.len();
                    self.versions.push(std::mem::take(&mut self.partial));
                    self.phase = Complete;
                }
            }
            (Complete, Action::Regenerate) => {
                self.phase = Streaming;
                self.feedback = None;
            }
            _ => {}
        }
    }
}

pub(super) struct Conversation {
    pub name: String,
    pub runs: Vec<Run>,
    pub queue: VecDeque<Request>,
}

impl Conversation {
    pub(super) fn new(name: String, phase: Option<Phase>, prompt: &str) -> Self {
        let mut runs = Vec::new();
        if let Some(phase) = phase {
            let mut run = Run::new(Request {
                prompt: prompt.into(),
                files: vec![File {
                    name: "navigation.md".into(),
                    size: 2048,
                }],
                ..Request::default()
            });
            run.phase = phase;
            run.plan_open = phase == Phase::Approval;
            match phase {
                Phase::Error => {
                    run.step = 1;
                    run.failed = true;
                }
                Phase::Complete => {
                    run.step = TOOLS.len();
                    run.versions.push(run.response());
                }
                Phase::Streaming => {
                    run.step = TOOLS.len();
                    run.partial = run.response().chars().take(80).collect();
                }
                _ => {}
            }
            runs.push(run);
        }
        Self {
            name,
            runs,
            queue: VecDeque::new(),
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.runs.last().is_some_and(|run| run.phase.busy())
    }

    pub(super) fn send(&mut self, request: Request, edit: Option<usize>) {
        if request.prompt.trim().is_empty() {
            return;
        }
        if let Some(index) = edit {
            if index >= self.runs.len() || self.busy() {
                return;
            }
            self.runs.truncate(index);
            self.queue.clear();
        }
        if self.busy() {
            self.queue.push_back(request);
        } else {
            self.runs.push(Run::new(request));
        }
    }

    pub(super) fn can_dequeue(&self) -> bool {
        !self.busy()
            && !self
                .runs
                .last()
                .is_some_and(|run| matches!(run.phase, Phase::Stopped | Phase::Error))
    }

    pub(super) fn send_queued(&mut self) {
        if self.can_dequeue()
            && let Some(request) = self.queue.pop_front()
        {
            self.send(request, None);
        }
    }

    pub(super) fn export(&self) -> String {
        let runs: Vec<_> = self
            .runs
            .iter()
            .enumerate()
            .map(|(i, run)| {
                let request = &run.request;
                let files: Vec<_> = request
                    .files
                    .iter()
                    .map(|f| json!({"name": f.name, "size": f.size}))
                    .collect();
                let tools: Vec<_> = request.tool_ids().map(|i| TOOLS[i].0).collect();
                json!({
                    "id": i + 1, "prompt": request.prompt, "attachments": files,
                    "model": MODELS[request.model], "effort": EFFORTS[request.effort],
                    "requireApproval": request.require_approval, "tools": tools, "scope": run.scope,
                    "phase": run.phase.status(), "step": run.step, "versions": run.versions,
                    "version": run.version, "feedback": run.feedback, "output": run.output(),
                })
            })
            .collect();
        serde_json::to_string_pretty(&runs).expect("JSON values are serializable")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(text: &str) -> Request {
        Request {
            prompt: text.into(),
            ..Request::default()
        }
    }

    #[test]
    fn queued_follow_ups_wait_for_approval_and_recovery() {
        let mut chat = Conversation::new("Review".into(), None, "");
        chat.send(
            Request {
                fail: true,
                ..request("Check the draft")
            },
            None,
        );
        chat.send(
            Request {
                model: 2,
                effort: 3,
                require_approval: false,
                ..request("What changed?")
            },
            None,
        );
        chat.send_queued();
        assert_eq!(chat.queue.len(), 1);
        let run = &mut chat.runs[0];
        run.apply(Action::Tick);
        assert_eq!(run.phase, Phase::Approval);
        run.apply(Action::Approve);
        run.apply(Action::Tick);
        assert_eq!(run.phase, Phase::Error);
        assert!(!chat.can_dequeue());
        let run = &mut chat.runs[0];
        run.apply(Action::Retry);
        run.apply(Action::Tick);
        assert_eq!(run.step, 1);
        run.apply(Action::Stop);
        run.apply(Action::Tick);
        assert_eq!(run.step, 1);
        run.apply(Action::Resume);
        for _ in 0..50 {
            run.apply(Action::Tick);
        }
        assert_eq!(run.phase, Phase::Complete);
        chat.send_queued();
        assert!(chat.queue.is_empty());
        assert_eq!(chat.runs[1].request.prompt, "What changed?");
        let export: serde_json::Value = serde_json::from_str(&chat.export()).unwrap();
        assert_eq!(export[0]["model"], "GPT-6.3 Astra");
        assert_eq!(export[0]["effort"], "Medium");
        assert_eq!(export[0]["requireApproval"], true);
        assert_eq!(export[1]["model"], "GPT-5.3-Codex");
        assert_eq!(export[1]["effort"], "Ultra");
        assert_eq!(export[1]["requireApproval"], false);
        let queued = &mut chat.runs[1];
        assert_eq!(queued.delay(), Duration::from_millis(1400));
        queued.apply(Action::Tick);
        assert_eq!(queued.phase, Phase::Tools);
        assert!(!queued.approved());
    }

    #[test]
    fn streaming_unicode_and_revisions_preserve_previous_outputs() {
        let mut run = Run::new(Request {
            require_approval: false,
            effort: 0,
            tools: [false; 3],
            ..request("Review the 🌍 change — 東京")
        });
        run.apply(Action::Tick);
        assert_eq!(run.phase, Phase::Tools);
        run.apply(Action::Tick);
        assert_eq!(run.phase, Phase::Streaming);
        assert_eq!(run.delay(), Duration::from_millis(20));
        for _ in 0..50 {
            run.apply(Action::Tick);
        }
        let first = run.output().to_owned();
        assert!(first.contains('🌍'));
        run.apply(Action::Regenerate);
        for _ in 0..50 {
            run.apply(Action::Tick);
        }
        assert_ne!(run.output(), first);
        run.version = 0;
        assert_eq!(run.output(), first);
    }

    #[test]
    fn editing_replaces_later_runs_only_when_idle() {
        let mut chat = Conversation::new("Example".into(), Some(Phase::Approval), PROMPT);
        chat.send(request("Ignored"), Some(0));
        assert_eq!(chat.runs[0].request.prompt, PROMPT);
        chat.runs[0].apply(Action::Decline);
        chat.send(request("Replacement"), Some(0));
        assert_eq!(chat.runs.len(), 1);
        let json: serde_json::Value = serde_json::from_str(&chat.export()).unwrap();
        assert_eq!(json[0]["prompt"], "Replacement");
    }
}
