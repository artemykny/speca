mod conflict;
pub(crate) use conflict::{Conflict, Resolution, Version};

use super::{Changes, Document, Edits, Group, Inspector, Name, Value};
use crate::{
    entities::{Catalog, SourceSnapshot},
    models::fields,
};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comment {
    pub selection: Option<Selection>,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub field: String,
    pub quote: String,
    pub offset: usize,
    pub revision: Option<usize>,
}

/// The Refresher reads these inputs once. Edits and comments can arrive during review.
#[derive(Clone, Default)]
pub struct Request {
    pub name: Name,
    pub attempt: usize,
    pub retry_reason: Option<String>,
    pub feedback: Vec<Comment>,
    /// A revision updates this proposal against the same saved inputs.
    pub previous_proposal: Option<Report>,
    pub content: HashMap<Name, Value>,
    pub source: Option<SourceSnapshot>,
    pub files: Vec<SourceSnapshot>,
    pub dependencies: Vec<(Name, u32)>,
    pub(crate) catalog: Catalog,
    source_changes: HashMap<Name, Changes>,
    baseline: Edits,
}

impl Request {
    fn source_model(&self, catalog: &Catalog) -> Inspector {
        let mut model = Inspector::new(catalog.clone());
        model.changes.clone_from(&self.source_changes);
        model
    }

    /// Keep field descriptions and other metadata that do not live in the source text.
    pub fn package_models(&self, proposal: &PackageEdit) -> (Inspector, Inspector) {
        let original = self.source_model(&self.catalog);
        let mut proposed = self.source_model(&proposal.catalog);
        for edit in &proposal.files {
            if let Some(text) = &edit.text
                && let Some(view) = proposed.catalog.source_view(edit.path)
            {
                // Invalid proposals still have a text diff. Approval checks every file again.
                let _ = (view.save)(&mut proposed, edit.path, text);
            }
        }
        (original, proposed)
    }
}

#[derive(Clone)]
pub enum Edit {
    Content(Name, Value),
    Source(String),
    Package(PackageEdit),
    AddDependency(Name),
    RemoveDependency(Name),
}

/// The integration supplies the identities of the proposed files and declarations.
#[derive(Clone)]
pub struct PackageEdit {
    pub catalog: Catalog,
    pub files: Vec<FileEdit>,
}

#[derive(Clone)]
pub struct FileEdit {
    pub path: Name,
    pub text: Option<String>,
}

#[derive(Clone, Copy)]
pub(crate) struct Dependency {
    pub target: Document,
    pub current: u32,
    pub recorded: Option<u32>,
    pub proposed: Option<u32>,
}

#[derive(Clone)]
pub enum Check {
    Passed(String),
    Unfinished(String),
}

#[derive(Clone, Default)]
pub struct Report {
    pub summary: String,
    pub edits: Vec<Edit>,
    pub checks: Vec<Check>,
}

impl Report {
    pub(crate) fn edited_files(&self) -> impl Iterator<Item = Name> + '_ {
        self.package()
            .into_iter()
            .flat_map(|p| p.files.iter().map(|f| f.path))
    }

    pub(crate) fn package(&self) -> Option<&PackageEdit> {
        self.edits.iter().find_map(|edit| match edit {
            Edit::Package(package) => Some(package),
            _ => None,
        })
    }

    pub(crate) fn source(&self) -> Option<&str> {
        self.edits.iter().find_map(|edit| match edit {
            Edit::Source(source) => Some(source.as_str()),
            _ => None,
        })
    }
}

#[derive(Clone)]
pub enum Outcome {
    Success(Report),
    /// A successful review with earlier proposals against the same saved inputs.
    Revised {
        earlier: Vec<Report>,
        latest: Report,
    },
    Failure {
        report: Report,
        /// Indices in the feedback sent with this attempt.
        addressed: Vec<usize>,
    },
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Phase {
    #[default]
    Ready,
    Running,
    Review,
    Conflict,
    Failed,
    Blocked,
    Approved,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Approval {
    #[default]
    Individual,
    Joint,
    Automatic,
}

#[derive(Clone)]
pub(crate) struct Revision {
    pub report: Report,
    pub dependencies: Vec<Dependency>,
}

#[derive(Clone)]
pub(crate) struct PendingComment {
    pub id: usize,
    pub comment: Comment,
    /// Edits made during a run are new work, even if the original was addressed.
    pub sent_as: Option<usize>,
}

#[derive(Clone, Default)]
pub(crate) struct Refresh {
    pub revisions: Vec<Revision>,
    pub selected_revision: Option<usize>,
    next_comment: usize,
    pub feedback: Vec<PendingComment>,
    pub phase: Phase,
    pub request: Request,
    pub report: Report,
    pub conflicts: Vec<Conflict>,
    pub dependencies: Vec<Dependency>,
    pub blocked: Option<String>,
    pub approval: Approval,
    pub dismissed: bool,
}

impl Refresh {
    pub(crate) fn selected(&self) -> Option<&Revision> {
        self.revisions.get(self.selected_revision?)
    }

    fn snapshot_comments(&mut self) -> Vec<Comment> {
        self.feedback
            .iter_mut()
            .enumerate()
            .map(|(i, entry)| {
                entry.sent_as = Some(i);
                entry.comment.clone()
            })
            .collect()
    }

    fn ready_for_review(&mut self, report: Report) {
        self.feedback.retain(|entry| entry.sent_as.is_none());
        self.phase = Phase::Review;
        self.report = report;
    }

    pub(crate) fn unchanged(&self) -> bool {
        matches!(self.phase, Phase::Review | Phase::Approved) && self.report.edits.is_empty()
    }

    pub(super) fn has_feedback(&self) -> bool {
        !self.feedback.is_empty()
            || matches!(self.phase, Phase::Review | Phase::Conflict | Phase::Blocked)
                && !self.request.feedback.is_empty()
    }

    pub(crate) fn can_approve(&self) -> bool {
        self.phase == Phase::Review && self.feedback.is_empty()
    }

    pub(crate) fn can_revise(&self) -> bool {
        self.phase == Phase::Review && !self.feedback.is_empty()
    }
}

impl Inspector {
    pub fn package_review(
        &self,
        name: Name,
        revision: Option<usize>,
    ) -> Option<(&Request, &PackageEdit)> {
        let r = self.refreshes.get(name)?;
        let report = match revision {
            Some(index) => &r.revisions.get(index)?.report,
            None => &r.report,
        };
        Some((&r.request, report.package()?))
    }

    pub fn refresh_result(&self, name: Name) -> Option<(&Report, Option<&str>)> {
        let r = self.refreshes.get(name)?;
        (!matches!(r.phase, Phase::Ready | Phase::Running))
            .then_some((&r.report, r.blocked.as_deref()))
    }

    pub(crate) fn refresh_phase(&self, name: Name) -> Option<Phase> {
        self.refreshes
            .get(name)
            .map(|r| r.phase)
            .filter(|phase| *phase != Phase::Ready)
    }

    pub fn add_feedback(&mut self, name: Name, text: &str) {
        self.add_comment(
            name,
            Comment {
                text: text.into(),
                selection: None,
            },
        );
    }

    pub fn add_comment(&mut self, name: Name, mut comment: Comment) {
        comment.text = comment.text.trim().to_owned();
        if !comment.text.is_empty() && self.catalog.document(name).external_source.is_none() {
            let refresh = self.refreshes.entry(name).or_default();
            let id = refresh.next_comment;
            refresh.next_comment += 1;
            refresh.feedback.push(PendingComment {
                id,
                comment,
                sent_as: None,
            });
        }
    }

    pub(crate) fn edit_comment(&mut self, name: Name, id: usize, comment: Comment) {
        let Some(entry) = self
            .refreshes
            .get_mut(name)
            .and_then(|r| r.feedback.iter_mut().find(|c| c.id == id))
        else {
            // The refresh completed while the user was editing its comment.
            self.add_comment(name, comment);
            return;
        };
        let text = comment.text.trim();
        if !text.is_empty() && entry.comment.text != text {
            entry.comment.text = text.to_owned();
            entry.sent_as = None;
        }
    }

    pub(crate) fn remove_comment(&mut self, name: Name, id: usize) {
        if let Some(r) = self.refreshes.get_mut(name) {
            r.feedback.retain(|entry| entry.id != id);
        }
    }

    pub(crate) fn entity_problem(&self, name: Name) -> Option<String> {
        fields::first_problem(&fields::values(name, self), &self.catalog).or_else(|| {
            self.dependencies(name)
                .find_map(|target| self.reference_problem(name, target))
        })
    }

    pub(super) fn dependencies(&self, name: Name) -> impl Iterator<Item = Name> + '_ {
        let source = self.catalog.document(name);
        self.candidates(source).into_iter().filter(move |&target| {
            self.reference(source, self.catalog.document(target), true)
                .is_some()
        })
    }

    fn reference_problem(&self, source: Name, target: Name) -> Option<String> {
        if self.catalog.kind(target) == "Unknown" || self.catalog.unresolved_field(source, target) {
            return Some(format!(
                "The dependency {} no longer exists.",
                self.catalog.dependency_label(source, target)
            ));
        }
        if let Some(path) = self.catalog.path(target)
            && self
                .catalog
                .parent(path)
                .is_some_and(|parent| self.catalog.key(parent) == source)
        {
            return Some(format!("{source} cannot depend on its child {target}."));
        }
        let mut path = vec![source];
        if self.path_to(target, source, &mut path, &mut HashSet::new()) {
            return Some(format!("Dependency cycle: {}.", path.join(" → ")));
        }
        None
    }

    pub(super) fn path_to(
        &self,
        name: Name,
        end: Name,
        path: &mut Vec<Name>,
        seen: &mut HashSet<Name>,
    ) -> bool {
        path.push(name);
        if name == end
            || seen.insert(name)
                && self
                    .dependencies(name)
                    .any(|next| self.path_to(next, end, path, seen))
        {
            return true;
        }
        path.pop();
        false
    }

    pub fn begin_revision(&mut self, name: Name) -> Option<&Request> {
        let r = self.refreshes.get(name)?;
        if !r.can_revise() || self.review_unsaved(name, r) || self.entity_problem(name).is_some() {
            return None;
        }
        if self.propagation.includes(name) {
            self.propagation.approval_error = None;
        }
        let r = self.refreshes.get_mut(name)?;
        // Propagation always shows the latest proposal, even when its tab shows history.
        r.selected_revision = None;
        r.request.feedback = r.snapshot_comments();
        r.request.attempt += 1;
        r.request.previous_proposal = Some(std::mem::take(&mut r.report));
        r.phase = Phase::Running;
        Some(&r.request)
    }

    pub fn begin_refresh(&mut self, name: Name) -> Option<&Request> {
        let doc = self.catalog.document(name);
        if doc.external_source.is_some()
            || doc.kind == "Unknown"
            || self.entity_problem(name).is_some()
            || self.refreshes.get(name).is_some_and(|r| {
                matches!(r.phase, Phase::Running | Phase::Review | Phase::Conflict)
            })
        {
            return None;
        }
        let content = self.content(name);
        let source = self
            .catalog
            .source_view(name)
            .map(|view| (view.snapshot)(self, name));
        let files: Vec<_> = self
            .catalog
            .children(name)
            .filter_map(|path| {
                let key = self.catalog.key(path);
                (self.catalog.file_key(key) == key).then_some(())?;
                let view = self.catalog.source_view(key)?;
                Some((view.snapshot)(self, key))
            })
            .collect();
        let mut source_changes = HashMap::new();
        let mut paths: HashSet<_> = files.iter().map(|s| s.file).collect();
        if let Some(snapshot) = &source
            && snapshot.file != name
        {
            paths.insert(snapshot.file);
        }
        if !paths.is_empty() {
            for (&path, changes) in &self.changes {
                if paths.contains(self.catalog.file_key(path)) {
                    source_changes.insert(path, changes.clone());
                }
            }
        }
        let mut baseline = Edits::default();
        if let Some(change) = self.changes.get_mut(name) {
            baseline.fields = change.editor.brief();
            change.pinned = true;
        }
        let mut dependencies = Vec::new();
        let mut comparison = Vec::new();
        for target in self.candidates(doc) {
            let original = self.catalog.document(target);
            let recorded = self.reference(doc, original, true);
            if recorded.is_some() {
                let document = self.current(original);
                let current = self.dependency_version(name, document);
                dependencies.push((target, current));
                comparison.push(Dependency {
                    target: document,
                    current,
                    recorded,
                    proposed: Some(current),
                });
                if let Some(change) = self.changes.get_mut(target) {
                    change.pinned = true;
                }
            } else if doc.initial_version(&self.catalog, original, true).is_some() {
                baseline.dependencies.insert(target, None);
            }
        }
        let refresh = self.refreshes.entry(name).or_default();
        refresh.revisions.clear();
        refresh.selected_revision = None;
        refresh.dependencies = comparison;
        refresh.dismissed = false;
        refresh.request = Request {
            name,
            attempt: refresh.request.attempt + 1,
            retry_reason: refresh.blocked.take(),
            feedback: refresh.snapshot_comments(),
            previous_proposal: None,
            content,
            source,
            files,
            catalog: self.catalog.clone(),
            source_changes,
            dependencies,
            baseline,
        };
        refresh.report = Report::default();
        refresh.conflicts.clear();
        refresh.phase = Phase::Running;
        Some(&refresh.request)
    }

    fn content(&self, name: Name) -> HashMap<Name, Value> {
        self.catalog
            .schema(self.catalog.kind(name))
            .fields
            .iter()
            .filter(|f| f.group == Group::Content)
            .filter_map(|f| Some((f.name, self.value(name, f.group, f.name)?.clone())))
            .collect()
    }

    pub fn finish_refresh(&mut self, name: Name, outcome: Outcome) {
        if self.refresh_phase(name) != Some(Phase::Running) {
            return;
        }
        let mut refresh = self.refreshes.remove(name).unwrap();
        if let Some(report) = refresh.request.previous_proposal.take() {
            refresh.revisions.push(Revision {
                report,
                dependencies: refresh.dependencies.clone(),
            });
            // Each proposal describes all its changes against the original dependencies.
            refresh.dependencies.retain(|d| d.recorded.is_some());
            for d in &mut refresh.dependencies {
                d.proposed = Some(d.current);
            }
        }
        match outcome {
            Outcome::Success(report) => refresh.ready_for_review(report),
            Outcome::Revised { earlier, latest } => {
                for report in earlier {
                    let mut dependencies = refresh.dependencies.clone();
                    self.propose_dependencies(name, &report, &mut dependencies);
                    refresh.revisions.push(Revision {
                        report,
                        dependencies,
                    });
                }
                refresh.ready_for_review(latest);
            }
            Outcome::Failure { report, addressed } => {
                refresh
                    .feedback
                    .retain(|entry| entry.sent_as.is_none_or(|i| !addressed.contains(&i)));
                refresh.phase = Phase::Failed;
                refresh.report = report;
            }
        }
        self.propose_dependencies(name, &refresh.report, &mut refresh.dependencies);
        for dependency in &refresh.dependencies {
            if dependency.recorded.is_none()
                && let Some(change) = self.changes.get_mut(dependency.target.name)
            {
                change.pinned = true;
            }
        }
        self.refreshes.insert(name, refresh);
        self.check_saved_file(name);
    }

    fn propose_dependencies(
        &self,
        owner: Name,
        report: &Report,
        dependencies: &mut Vec<Dependency>,
    ) {
        for edit in &report.edits {
            match edit {
                Edit::AddDependency(target) => {
                    if dependencies.iter().any(|dep| dep.target.name == *target) {
                        continue;
                    }
                    let doc = self.current(self.catalog.document(target));
                    let current = self.dependency_version(owner, doc);
                    dependencies.push(Dependency {
                        target: doc,
                        current,
                        recorded: None,
                        proposed: Some(current),
                    });
                }
                Edit::RemoveDependency(target) => {
                    if let Some(dependency) = dependencies
                        .iter_mut()
                        .find(|dep| dep.target.name == *target && dep.recorded.is_some())
                    {
                        dependency.proposed = None;
                    }
                }
                Edit::Content(..) | Edit::Source(_) | Edit::Package(_) => {}
            }
        }
    }

    fn approval_problem(&self, name: Name, refresh: &Refresh) -> Option<String> {
        if let Some(problem) = self.entity_problem(name) {
            return Some(problem);
        }
        let doc = self.catalog.document(name);
        let mut edited_targets = HashSet::new();
        let mut edited_source = false;
        for edit in &refresh.report.edits {
            match edit {
                Edit::Source(_) | Edit::Package(_) => {
                    if edited_source {
                        return Some("There are conflicting source edits.".into());
                    }
                    edited_source = true;
                }
                Edit::Content(field, value) => {
                    if refresh.request.source.is_some() || refresh.report.package().is_some() {
                        return Some("Edit the source instead of its individual fields.".into());
                    }
                    let Some(definition) = self
                        .catalog
                        .schema(doc.kind)
                        .fields
                        .iter()
                        .find(|f| f.group == Group::Content && f.name == *field)
                    else {
                        return Some(format!("Unknown content field “{field}”."));
                    };
                    if let Some(reason) = definition.problem(Some(value), &self.catalog) {
                        return Some(format!("{field} · {reason}"));
                    }
                }
                Edit::AddDependency(target) | Edit::RemoveDependency(target) => {
                    if !edited_targets.insert(target) {
                        return Some(format!(
                            "There are conflicting dependency edits for {target}."
                        ));
                    }
                    let adding = matches!(edit, Edit::AddDependency(_));
                    let was_present = refresh
                        .request
                        .dependencies
                        .iter()
                        .any(|(key, _)| key == target);
                    let present = self
                        .reference(doc, self.catalog.document(target), true)
                        .is_some();
                    if present != was_present {
                        return Some(format!(
                            "The dependency on {target} changed. Retry with the saved version."
                        ));
                    }
                    if adding && let Some(reason) = self.reference_problem(name, target) {
                        return Some(reason);
                    }
                    if adding == present || !doc.candidates().any(|candidate| candidate == *target)
                    {
                        return Some(format!("{target} is not an available dependency."));
                    }
                }
            }
        }
        None
    }

    fn apply_source(&mut self, name: Name, refresh: &Refresh) -> Result<(), Name> {
        if let Some(package) = refresh.report.package() {
            return self.apply_package(name, &refresh.request, package, |file| {
                !refresh.conflicts.iter().any(|c| c.file == file)
            });
        }
        let Some(text) = refresh.report.source() else {
            return Ok(());
        };
        let view = self
            .catalog
            .source_view(name)
            .ok_or("This entity has no editable source.")?;
        (view.save)(self, name, text)
    }

    // Validate the whole proposal before publishing any file. Conflicts defer
    // individual writes, including the declarations owned by those files.
    fn apply_package(
        &mut self,
        name: Name,
        request: &Request,
        proposal: &PackageEdit,
        publish: impl Fn(Name) -> bool,
    ) -> Result<(), Name> {
        let mut staged = Self::new(proposal.catalog.clone());
        staged.changes.clone_from(&self.changes);
        let mut paths = HashSet::new();
        for edit in &proposal.files {
            let file = edit.path;
            if !paths.insert(file) {
                return Err("The proposal contains duplicate edits to one file.");
            }
            let before = request.files.iter().find(|s| s.file == file);
            if before.is_some() && request.catalog.parent(file) != Some(name) {
                return Err("The file is outside this package.");
            }
            match &edit.text {
                Some(text) if staged.catalog.parent(file) == Some(name) => {
                    let view = staged
                        .catalog
                        .source_view(file)
                        .ok_or("Unknown source file.")?;
                    (view.save)(&mut staged, file, text)?;
                    staged.save(file);
                }
                None if before.is_some() && staged.catalog.path(file).is_none() => {}
                _ => return Err("The proposed files do not match the package."),
            }
        }
        for (from, to) in [
            (&request.catalog, &staged.catalog),
            (&staged.catalog, &request.catalog),
        ] {
            if from.entries.iter().any(|&path| {
                let key = from.key(path);
                to.path(key) != Some(path) && !paths.contains(from.file_key(key))
            }) {
                return Err("The package contains changes outside the reviewed files.");
            }
        }
        let (published, held): (HashSet<_>, HashSet<_>) =
            paths.into_iter().partition(|&file| publish(file));
        if !held.is_empty() {
            staged
                .changes
                .retain(|&key, _| !held.contains(staged.catalog.file_key(key)));
            staged.changes.extend(
                self.changes
                    .iter()
                    .filter(|&(&key, _)| held.contains(self.catalog.file_key(key)))
                    .map(|(&key, changes)| (key, changes.clone())),
            );
        }
        // Keep files already published by other proposals from the same starting catalog.
        staged.catalog = self.catalog.with_files_from(&staged.catalog, &published);
        // A removed declaration can belong to a file that is still present.
        let keep = |key| self.catalog.path(key).is_none() || staged.catalog.path(key).is_some();
        staged.changes.retain(|&key, _| keep(key));
        self.refreshes.retain(|&key, _| keep(key));
        self.autonomy.retain(|&key, _| keep(key));
        self.catalog = staged.catalog;
        self.changes = staged.changes;
        Ok(())
    }

    fn review_unsaved(&self, name: Name, refresh: &Refresh) -> bool {
        self.unsaved(self.catalog.file_key(name))
            || refresh.report.edited_files().any(|file| self.unsaved(file))
    }

    pub(crate) fn approve_iteration(&mut self) -> bool {
        if !self.can_approve_iteration()
            || self
                .propagation
                .current
                .iter()
                .any(|&name| self.review_unsaved(name, &self.refreshes[name]))
        {
            return false;
        }
        match self.stage_iteration() {
            Ok(staged) => {
                *self = staged;
                true
            }
            Err(reason) => {
                self.propagation.approval_error = Some(reason);
                false
            }
        }
    }

    fn stage_iteration(&self) -> Result<Self, String> {
        // Check each proposal against the same saved inputs. Publish the worktree,
        // refresh baselines and approval history only after checking the final graph.
        let mut staged = self.clone();
        staged.propagation.approval_error = None;
        let mut files = HashSet::new();
        for &name in &self.propagation.current {
            let refresh = &self.refreshes[name];
            if let Some(reason) = self.approval_problem(name, refresh) {
                return Err(format!("{name} · {reason}"));
            }
            if !staged.refreshes.contains_key(name) {
                return Err(format!("{name} was removed by another proposal."));
            }
            staged.apply_approval(name, Approval::Joint, None);
            let result = &staged.refreshes[name];
            if let Some(reason) = &result.blocked {
                return Err(format!("{name} · {reason}"));
            }
            // Only a change on disk should offer Keep disk / Accept refresh.
            if result.phase == Phase::Conflict && result.conflicts != self.conflicts(name, refresh)
            {
                return Err(format!(
                    "{name} overlaps another proposal in this iteration."
                ));
            }
            files.extend(refresh.report.edited_files());
        }
        let affected = staged.catalog.documents.iter().filter_map(|doc| {
            files
                .contains(staged.catalog.file_key(doc.name))
                .then_some(doc.name)
        });
        for name in self.propagation.current.iter().copied().chain(affected) {
            if !staged.refreshes.contains_key(name) && self.propagation.includes(name) {
                return Err(format!("{name} was removed by another proposal."));
            }
            if let Some(reason) = staged.entity_problem(name) {
                return Err(format!("{name} · {reason}"));
            }
        }
        Ok(staged)
    }

    /// Validate first, then publish only files that still match the request.
    pub fn approve_refresh(&mut self, name: Name, automatic: bool) {
        let Some(refresh) = self.refreshes.get(name).filter(|r| r.can_approve()) else {
            return;
        };
        if self.review_unsaved(name, refresh) {
            return;
        }
        let problem = self.approval_problem(name, refresh);
        if self.propagation.includes(name) {
            self.propagation.approval_error = None;
        }
        let approval = if automatic {
            Approval::Automatic
        } else {
            Approval::Individual
        };
        self.apply_approval(name, approval, problem);
    }

    fn apply_approval(&mut self, name: Name, approval: Approval, problem: Option<String>) {
        let mut refresh = self.refreshes.remove(name).unwrap();
        refresh.selected_revision = None;
        refresh.approval = approval;
        refresh.conflicts = self.conflicts(name, &refresh);
        let problem = problem.or_else(|| {
            if !refresh.conflicts.is_empty() && refresh.report.package().is_none() {
                return None;
            }
            self.apply_source(name, &refresh).err().map(str::to_owned)
        });
        if let Some(problem) = problem {
            refresh.conflicts.clear();
            refresh.phase = Phase::Blocked;
            refresh.blocked = Some(problem);
        } else if !refresh.conflicts.is_empty() {
            refresh.phase = Phase::Conflict;
            if self.propagation.includes(name) {
                self.propagation.expanded.insert(name);
            }
        } else {
            self.complete_refresh(name, &mut refresh);
        }
        self.refreshes.insert(name, refresh);
    }

    fn complete_refresh(&mut self, name: Name, refresh: &mut Refresh) {
        let kept = refresh.report.package().is_none()
            && refresh
                .conflicts
                .iter()
                .any(|c| c.resolution == Some(Resolution::Disk));
        let doc = self.catalog.document(name);
        let mut baseline = std::mem::take(&mut refresh.request.baseline);
        if kept {
            refresh.dependencies.retain(|dep| dep.recorded.is_some());
        }
        for dep in &mut refresh.dependencies {
            let target = dep.target.name;
            let original = self.catalog.document(target);
            if kept {
                dep.proposed = refresh
                    .request
                    .dependencies
                    .iter()
                    .find_map(|&(id, version)| (id == target).then_some(version));
            }
            // Editing a declaration also advances its own source file.
            if refresh.report.source().is_some()
                && dep.proposed.is_some()
                && target == self.catalog.file_key(name)
            {
                dep.proposed = Some(self.dependency_version(name, self.current(original)));
            }
            if self.reference(doc, original, true) == dep.recorded {
                self.set_dependency(name, target, dep.proposed);
            }
            if dep.proposed != doc.initial_version(&self.catalog, original, true) {
                baseline.dependencies.insert(target, dep.proposed);
            } else {
                baseline.dependencies.remove(target);
            }
        }
        // A conflict has already selected the entire file, including unchanged fields.
        if refresh.conflicts.is_empty() {
            for edit in &refresh.report.edits {
                if let Edit::Content(field, value) = edit {
                    self.change(name, Group::Content, field, value.clone());
                }
            }
        }
        self.changes.entry(name).or_default().baseline = baseline;
        self.save(name);
        refresh.phase = Phase::Approved;
        self.propagation.approved(name);
    }
}
