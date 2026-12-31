use super::WorkspaceScreen;
use crate::models::inspector::{
    Inspector,
    refresh::{Outcome, Phase, Request},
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
            model.begin_refresh(name)?;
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
                    && model.automatic_approval(target)
            })
            .map(|(&target, _)| target)
            .collect();
        for target in pending {
            self.approve_refresh(self.branch, target, true, cx);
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
        let session = self.session_for(branch);
        if !self.sidebar.branches.read(cx).local[&branch].active
            || session.review_file(name, cx).1.unsaved()
        {
            return;
        }
        let previous = session.inspector.read(cx).catalog().clone();
        session
            .inspector
            .update(cx, |model, _| model.approve_refresh(name, automatic));
        let model = session.inspector.read(cx);
        let Some(refresh) = model.refreshes.get(name) else {
            return;
        };
        match refresh.phase {
            Phase::Approved if !refresh.report.edits.is_empty() => {
                let files: Vec<_> = refresh.report.edited_files().collect();
                if !files.is_empty() {
                    let current = model.catalog().clone();
                    session
                        .navigation
                        .update(cx, |nav, _| nav.close_removed(&previous, &current));
                }
                session.editor.update(cx, |state, _| {
                    state.reload_content(name);
                    for file in files {
                        state.reload_content(file);
                    }
                });
            }
            Phase::Blocked if automatic => self.start_refresh(branch, name, cx),
            _ => {}
        }
        self.advance_propagation(branch, cx);
        cx.notify();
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
