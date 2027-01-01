use super::{
    Inspector, Name,
    refresh::{Outcome, Phase},
};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Stage {
    #[default]
    Preview,
    Refreshing,
    Review,
    Waiting,
    Complete,
    Canceled,
}

#[derive(Clone, Default)]
pub(crate) struct Propagation {
    pub stage: Stage,
    pub iteration: usize,
    pub current: Vec<Name>,
    pub completed: Vec<(usize, Name)>,
    pub expanded: HashSet<Name>,
    pub approval_error: Option<String>,
    automatic: bool,
    // Results stay private until every refresh in this iteration succeeds.
    finished: Vec<(Name, Outcome)>,
}

impl Propagation {
    pub(super) fn remove_entity(&mut self, name: Name) {
        self.current.retain(|&key| key != name);
        self.completed.retain(|&(_, key)| key != name);
        self.finished.retain(|(key, _)| *key != name);
        self.expanded.remove(name);
    }

    pub fn active(&self) -> bool {
        matches!(
            self.stage,
            Stage::Refreshing | Stage::Review | Stage::Waiting
        )
    }

    pub fn includes(&self, name: Name) -> bool {
        self.active() && self.current.contains(&name)
    }

    pub fn contains(&self, name: Name) -> bool {
        self.current.contains(&name) || self.completed.iter().any(|&(_, key)| key == name)
    }

    pub fn finished(&self, name: Name) -> bool {
        self.finished.iter().any(|&(key, _)| key == name)
    }

    pub(super) fn approved(&mut self, name: Name) {
        if !self.current.contains(&name) {
            return;
        }
        self.approval_error = None;
        self.current.retain(|&key| key != name);
        self.completed.push((self.iteration, name));
        if self.expanded.remove(name)
            && !self.current.iter().any(|key| self.expanded.contains(key))
            && let Some(&next) = self.current.first()
        {
            self.expanded.insert(next);
        }
    }
}

pub(crate) struct Candidate {
    pub name: Name,
    pub reason: String,
    pub blockers: Vec<Name>,
    pub changed_inputs: Vec<(Name, u32, u32)>,
}

#[derive(Default)]
pub(crate) struct Plan {
    pub ready: Vec<Candidate>,
    pub waiting: Vec<Candidate>,
    pub invalid: Vec<Candidate>,
}

impl Inspector {
    fn problem(&self, name: Name, incomplete: &impl Fn(Name) -> bool) -> Option<String> {
        if incomplete(name) {
            return Some("Finish editing the invalid field before refreshing.".into());
        }
        self.entity_problem(name)
    }

    // Look through fresh intermediates to find the dependencies the user can act on.
    fn blockers(
        &self,
        name: Name,
        incomplete: &impl Fn(Name) -> bool,
        seen: &mut HashSet<Name>,
        blocked: &mut Vec<Name>,
    ) {
        if !seen.insert(name) || self.catalog.document(name).external_source.is_some() {
            return;
        }
        let inputs = self.inputs(name, true);
        if inputs.outdated_reason.is_some() || self.problem(name, incomplete).is_some() {
            blocked.push(name);
            return;
        }
        for (dep, _) in inputs.depends_on {
            self.blockers(dep.name, incomplete, seen, blocked);
        }
    }

    pub(crate) fn propagation_plan(&self, incomplete: impl Fn(Name) -> bool) -> Plan {
        let mut plan = Plan::default();
        for &path in self.catalog.entries.iter() {
            let name = self.catalog.key(path);
            if self.catalog.document(name).external_source.is_some()
                || matches!(
                    self.refresh_phase(name),
                    Some(Phase::Review | Phase::Conflict | Phase::Running)
                )
            {
                continue;
            }
            let inputs = self.inputs(name, true);
            let Some(mut reason) = inputs.outdated_reason else {
                continue;
            };
            if let Some(entry) = self.refreshes.get(name).and_then(|r| r.feedback.first()) {
                reason = format!("“{}”", entry.comment.text);
            }
            let mut seen = HashSet::new();
            let mut blockers = Vec::new();
            let mut changed_inputs = Vec::new();
            for (dep, recorded) in inputs.depends_on {
                let current = self.dependency_version(name, dep);
                if current != recorded {
                    changed_inputs.push((dep.name, recorded, current));
                }
                self.blockers(dep.name, &incomplete, &mut seen, &mut blockers);
            }
            if self.propagation.includes(name) {
                continue;
            }
            let mut item = Candidate {
                name,
                reason,
                blockers,
                changed_inputs,
            };
            if let Some(problem) = self.problem(name, &incomplete) {
                item.reason = problem;
                plan.invalid.push(item);
            } else if item.blockers.is_empty() {
                plan.ready.push(item);
            } else {
                plan.waiting.push(item);
            }
        }
        // A fresh dependency can still be invalid and need a fix before work can resume.
        for &name in plan.waiting.iter().flat_map(|item| &item.blockers) {
            if !plan.invalid.iter().any(|item| item.name == name)
                && let Some(reason) = self.problem(name, &incomplete)
            {
                plan.invalid.push(Candidate {
                    name,
                    reason,
                    blockers: Vec::new(),
                    changed_inputs: Vec::new(),
                });
            }
        }
        plan
    }

    pub(crate) fn can_advance(&self) -> bool {
        self.propagation.active() && self.propagation.current.is_empty()
    }

    pub(crate) fn can_approve_iteration(&self) -> bool {
        let run = &self.propagation;
        run.stage == Stage::Review
            && !run.automatic
            && !run.current.is_empty()
            && run
                .current
                .iter()
                .all(|&name| self.refreshes.get(name).is_some_and(|r| r.can_approve()))
    }

    pub(crate) fn propagating(&self) -> bool {
        let run = &self.propagation;
        run.stage == Stage::Refreshing
            && run.current.iter().any(|&name| {
                !run.finished(name) && self.refresh_phase(name) == Some(Phase::Running)
            })
    }

    pub(crate) fn automatic_approval(&self, name: Name) -> bool {
        if self.propagation.current.contains(&name) {
            self.propagation.stage == Stage::Review && self.propagation.automatic
        } else {
            self.independent(name)
        }
    }

    pub(crate) fn schedule_iteration(&mut self, plan: Plan) -> Vec<Name> {
        let run = &mut self.propagation;
        if !run.current.is_empty() {
            // Stopping keeps pending reviews. Resume them without rerunning the refreshes.
            if run.stage == Stage::Canceled {
                run.stage = Stage::Review;
            }
            return Vec::new();
        }
        if !run.active() && plan.ready.is_empty() {
            return Vec::new();
        }
        run.stage = if !plan.ready.is_empty() {
            // Open history tabs keep their iteration numbers across restarts.
            run.iteration += 1;
            run.current = plan.ready.into_iter().map(|item| item.name).collect();
            run.expanded.retain(|name| !run.current.contains(name));
            run.completed
                .retain(|(_, name)| !run.current.contains(name));
            Stage::Refreshing
        } else if !plan.waiting.is_empty() || !plan.invalid.is_empty() {
            Stage::Waiting
        } else {
            Stage::Complete
        };
        run.current.clone()
    }

    /// Return the entities whose refreshed inputs can be recorded automatically.
    pub(crate) fn collect_refresh(&mut self, name: Name, outcome: Outcome) -> Vec<Name> {
        // Revising a pending proposal keeps the same review open, even if the
        // other entities that required manual approval are already approved.
        if self
            .refreshes
            .get(name)
            .is_some_and(|r| r.request.previous_proposal.is_some())
        {
            self.finish_refresh(name, outcome);
            return Vec::new();
        }
        if !self.propagation.includes(name) {
            self.finish_refresh(name, outcome);
            return if self.refresh_phase(name) == Some(Phase::Review) && self.independent(name) {
                vec![name]
            } else {
                Vec::new()
            };
        }
        if matches!(outcome, Outcome::Failure { .. }) {
            self.finish_refresh(name, outcome);
            return Vec::new();
        }
        self.propagation.finished.push((name, outcome));
        if self.propagation.current.iter().any(|&key| {
            !self.propagation.finished(key)
                && !matches!(
                    self.refresh_phase(key),
                    Some(Phase::Review | Phase::Conflict | Phase::Approved)
                )
        }) {
            return Vec::new();
        }
        let automatic = self
            .propagation
            .current
            .iter()
            .all(|&key| self.independent(key));
        self.propagation.automatic = automatic;
        let mut approvals = Vec::new();
        for (key, result) in std::mem::take(&mut self.propagation.finished) {
            self.finish_refresh(key, result);
            if automatic {
                approvals.push(key);
            }
        }
        self.propagation.stage = Stage::Review;
        self.propagation
            .current
            .sort_by_key(|name| self.refreshes[*name].unchanged());
        if let Some(&name) = self.propagation.current.iter().find(|&&key| {
            self.refreshes
                .get(key)
                .is_some_and(|r| r.phase == Phase::Review && !r.report.edits.is_empty())
        }) {
            self.propagation.expanded.insert(name);
        }
        approvals
    }

    pub(crate) fn cancel_propagation(&mut self) -> Vec<Name> {
        if !self.propagation.active() {
            return Vec::new();
        }
        let run = &mut self.propagation;
        run.stage = Stage::Canceled;
        run.approval_error = None;
        run.finished.clear();
        let mut stopped = Vec::new();
        for name in std::mem::take(&mut run.current) {
            let Some(r) = self.refreshes.get_mut(name) else {
                continue;
            };
            match r.phase {
                Phase::Running => {
                    r.phase = Phase::Ready;
                    stopped.push(name);
                }
                Phase::Review | Phase::Conflict => run.current.push(name),
                _ => {}
            }
        }
        stopped
    }
}
