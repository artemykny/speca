use super::WorkspaceScreen;
use crate::entities::Catalog;
use crate::models::inspector::{
    Inspector,
    refresh::{Outcome, Phase, Request, Resolution},
};
use gpui::{App, Context, Task};

type Name = &'static str;
pub(crate) type Refresher = dyn Fn(&Inspector, &Request, &App) -> Task<Outcome>;

impl WorkspaceScreen {
    pub fn set_refresher(
        &mut self,
        run: impl Fn(&Inspector, &Request, &App) -> Task<Outcome> + 'static,
    ) {
        self.refresher = Some(Box::new(run));
    }

    pub(crate) fn start_refresh(&mut self, branch: usize, name: Name, cx: &mut Context<Self>) {
        self.run_refresh(branch, name, Inspector::begin_refresh, cx);
    }

    pub(crate) fn request_revision(&mut self, name: Name, cx: &mut Context<Self>) {
        self.run_refresh(self.branch, name, Inspector::begin_revision, cx);
    }

    fn run_refresh(
        &mut self,
        branch: usize,
        name: Name,
        begin: fn(&mut Inspector, Name) -> Option<&Request>,
        cx: &mut Context<Self>,
    ) {
        let Some(run) = &self.refresher else { return };
        let session = self.session_for(branch);
        let catalog = session.inspector.read(cx).catalog();
        if !self.sidebar.branches.read(cx).local[&branch].active
            || session
                .editor
                .read(cx)
                .file_incomplete(catalog, catalog.file_key(name))
        {
            return;
        }
        let Some(result) = session.inspector.update(cx, |model, cx| {
            begin(model, name)?;
            Some(run(model, &model.refreshes[name].request, cx))
        }) else {
            return;
        };
        let task = cx.spawn(async move |screen, cx| {
            let outcome = result.await;
            _ = screen.update(cx, |g, cx| {
                g.session_for_mut(branch).refresh_tasks.remove(name);
                let approvals = g
                    .session_for(branch)
                    .inspector
                    .update(cx, |model, _| model.collect_refresh(name, outcome));
                for target in approvals {
                    g.approve_refresh(branch, target, true, cx);
                }
                cx.notify();
            });
        });
        self.session_for_mut(branch)
            .refresh_tasks
            .insert(name, task);
        cx.notify();
    }

    pub(super) fn resume_approvals(&mut self, name: Name, cx: &mut Context<Self>) {
        let model = self.session().inspector.read(cx);
        let file = model.catalog().file_key(name);
        let pending: Vec<_> = model
            .refreshes
            .iter()
            .filter(|&(&target, r)| {
                r.phase == Phase::Review
                    && (model.catalog().file_key(target) == file
                        || r.report.edited_files().any(|path| path == file))
            })
            .map(|(&target, _)| target)
            .collect();
        for target in pending {
            if self.session().inspector.read(cx).automatic_approval(target) {
                self.approve_refresh(self.branch, target, true, cx);
            } else {
                self.session()
                    .inspector
                    .update(cx, |m, _| m.check_saved_file(target));
            }
        }
        self.advance_propagation(self.branch, cx);
    }

    pub(crate) fn approve_refresh(
        &mut self,
        branch: usize,
        name: Name,
        automatic: bool,
        cx: &mut Context<Self>,
    ) {
        self.apply_review(branch, name, automatic, None, cx);
    }

    pub(crate) fn approve_iteration(&mut self, cx: &mut Context<Self>) {
        let branch = self.branch;
        let branches = self.sidebar.branches.read(cx);
        let session = self.session();
        let model = session.inspector.read(cx);
        if branch == branches.primary
            || !branches.local[&branch].active
            || session.navigation.read(cx).selected_iteration().is_some()
            || !model.can_approve_iteration()
            || model
                .propagation
                .current
                .iter()
                .any(|&name| session.review_file(name, cx).1.unsaved())
        {
            return;
        }
        let previous = model.catalog().clone();
        let names = model.propagation.current.clone();
        if session
            .inspector
            .update(cx, |model, _| model.approve_iteration())
        {
            for name in names {
                self.sync_review(branch, name, &previous, None, cx);
            }
            self.advance_propagation(branch, cx);
        }
        cx.notify();
    }

    pub(crate) fn resolve_conflict(
        &mut self,
        name: Name,
        file: Name,
        revision: usize,
        choice: Resolution,
        cx: &mut Context<Self>,
    ) {
        let model = self.session().inspector.read(cx);
        if !model.refreshes.get(name).is_some_and(|r| {
            r.conflicts
                .iter()
                .any(|c| c.file == file && c.revision == revision && c.resolution.is_none())
        }) {
            return;
        }
        self.apply_review(self.branch, name, false, Some((file, choice)), cx);
    }

    fn apply_review(
        &mut self,
        branch: usize,
        name: Name,
        automatic: bool,
        resolution: Option<(Name, Resolution)>,
        cx: &mut Context<Self>,
    ) {
        let session = self.session_for(branch);
        if !self.sidebar.branches.read(cx).local[&branch].active
            || match resolution {
                Some((file, _)) => {
                    session.file_state(file, cx).unsaved() || session.file_state(name, cx).unsaved()
                }
                None => session.review_file(name, cx).1.unsaved(),
            }
        {
            return;
        }
        let model = session.inspector.read(cx);
        let previous = model.catalog().clone();
        let standalone = !model.propagation.current.contains(&name);
        session.inspector.update(cx, |model, _| match resolution {
            Some((file, choice)) => model.resolve_conflict(name, file, choice),
            None => model.approve_refresh(name, automatic),
        });
        self.sync_review(branch, name, &previous, resolution, cx);
        let model = session.inspector.read(cx);
        if let Some(refresh) = model.refreshes.get(name) {
            let refresh_again = standalone
                && refresh.phase == Phase::Approved
                && refresh
                    .conflicts
                    .iter()
                    .any(|c| c.resolution == Some(Resolution::Disk))
                && model.details(name, true).outdated_reason.is_some();
            if refresh_again || automatic && refresh.phase == Phase::Blocked {
                self.start_refresh(branch, name, cx);
            }
        }
        self.advance_propagation(branch, cx);
        cx.notify();
    }

    fn sync_review(
        &self,
        branch: usize,
        name: Name,
        previous: &Catalog,
        resolution: Option<(Name, Resolution)>,
        cx: &mut Context<Self>,
    ) {
        let session = self.session_for(branch);
        let model = session.inspector.read(cx);
        let Some(refresh) = model.refreshes.get(name) else {
            return;
        };
        if matches!(refresh.phase, Phase::Approved | Phase::Conflict)
            && !refresh.report.edits.is_empty()
        {
            let approved = refresh.phase == Phase::Approved;
            let files: Vec<_> = refresh
                .report
                .edited_files()
                .filter(|&file| match resolution {
                    Some((target, choice)) => file == target && choice == Resolution::Refresh,
                    None => !refresh.conflicts.iter().any(|c| c.file == file),
                })
                .collect();
            if !files.is_empty() {
                let current = model.catalog().clone();
                session
                    .navigation
                    .update(cx, |nav, _| nav.close_removed(previous, &current));
            }
            session.editor.update(cx, |state, _| {
                if approved {
                    state.reload_content(name);
                }
                for file in files {
                    state.reload_content(file);
                }
            });
        }
    }

    pub fn start_propagation(&mut self, cx: &mut Context<Self>) {
        if !self.session().inspector.read(cx).propagation.active() {
            self.run_iteration(self.branch, cx);
        }
    }

    fn advance_propagation(&mut self, branch: usize, cx: &mut Context<Self>) {
        if self.session_for(branch).inspector.read(cx).can_advance() {
            self.run_iteration(branch, cx);
        }
    }

    fn run_iteration(&mut self, branch: usize, cx: &mut Context<Self>) {
        let branches = self.sidebar.branches.read(cx);
        if self.refresher.is_none() || branch == branches.primary || !branches.local[&branch].active
        {
            return;
        }
        let session = self.session_for(branch);
        let plan = session.propagation_plan(cx);
        let ready = session
            .inspector
            .update(cx, |model, _| model.schedule_iteration(plan));
        for name in ready {
            self.start_refresh(branch, name, cx);
        }
        cx.notify();
    }

    pub(crate) fn cancel_propagation(&mut self, cx: &mut Context<Self>) {
        let session = self.session_mut();
        let stopped = session
            .inspector
            .update(cx, |model, _| model.cancel_propagation());
        for name in stopped {
            session.refresh_tasks.remove(name);
        }
        cx.notify();
    }
}
