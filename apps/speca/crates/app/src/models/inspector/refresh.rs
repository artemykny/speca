use super::{Changes, Document, Edits, Group, Inspector, Name, Value};
use crate::{
    entities::{Catalog, SourceSnapshot},
    models::fields,
};
use std::collections::{HashMap, HashSet};

/// The Refresher reads these inputs once. Edits and comments can arrive during review.
#[derive(Default)]
pub struct Request {
    pub name: Name,
    pub attempt: usize,
    pub retry_reason: Option<String>,
    pub feedback: Vec<String>,
    pub content: HashMap<Name, Value>,
    pub source: Option<SourceSnapshot>,
    pub files: Vec<SourceSnapshot>,
    pub dependencies: Vec<(Name, u32)>,
    catalog: Catalog,
    package_changes: HashMap<Name, Changes>,
    baseline: Edits,
}

impl Request {
    /// Keep field descriptions and other metadata that do not live in the source text.
    pub fn package_models(&self, proposal: &PackageEdit) -> (Inspector, Inspector) {
        let mut original = Inspector::new(self.catalog.clone());
        original.changes.clone_from(&self.package_changes);
        let mut proposed = Inspector::new(proposal.catalog.clone());
        proposed.changes.clone_from(&self.package_changes);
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

pub enum Edit {
    Content(Name, Value),
    Source(String),
    Package(PackageEdit),
    AddDependency(Name),
    RemoveDependency(Name),
}

/// The integration supplies the identities of the proposed files and declarations.
pub struct PackageEdit {
    pub catalog: Catalog,
    pub files: Vec<FileEdit>,
}

pub struct FileEdit {
    pub path: Name,
    pub text: Option<String>,
}

#[derive(Clone, Copy)]
pub(crate) struct Dependency {
    pub target: Document,
    pub recorded: Option<u32>,
    pub proposed: Option<u32>,
}

pub enum Check {
    Passed(String),
    Unfinished(String),
}

#[derive(Default)]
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

pub enum Outcome {
    Success(Report),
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
    Failed,
    Blocked,
    Approved,
}

#[derive(Default)]
pub(crate) struct Refresh {
    pub draft: String,
    pub feedback: Vec<String>,
    pub phase: Phase,
    pub request: Request,
    pub report: Report,
    pub dependencies: Vec<Dependency>,
    pub blocked: Option<String>,
    pub automatic: bool,
    pub dismissed: bool,
}

impl Refresh {
    pub(crate) fn unchanged(&self) -> bool {
        matches!(self.phase, Phase::Review | Phase::Approved) && self.report.edits.is_empty()
    }

    pub(super) fn has_feedback(&self) -> bool {
        !self.feedback.is_empty()
            || matches!(self.phase, Phase::Review | Phase::Blocked)
                && !self.request.feedback.is_empty()
    }

    pub fn submit(&mut self) {
        let text = self.draft.trim();
        if !text.is_empty() {
            self.feedback.push(text.to_owned());
            self.draft.clear();
        }
    }
}

impl Inspector {
    pub fn package_review(&self, name: Name) -> Option<(&Request, &PackageEdit)> {
        let r = self.refreshes.get(name)?;
        Some((&r.request, r.report.package()?))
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
        let text = text.trim();
        if !text.is_empty() && self.catalog.document(name).external_source.is_none() {
            self.refreshes
                .entry(name)
                .or_default()
                .feedback
                .push(text.into());
        }
    }

    pub(crate) fn entity_problem(&self, name: Name) -> Option<String> {
        fields::first_problem(&fields::values(name, self), &self.catalog).or_else(|| {
            self.dependencies(name)
                .find_map(|target| self.reference_problem(name, target))
        })
    }

    fn dependencies(&self, name: Name) -> impl Iterator<Item = Name> + '_ {
        let source = self.catalog.document(name);
        source.candidates().filter(move |&target| {
            self.reference(source, self.catalog.document(target), true)
                .is_some()
        })
    }

    fn reference_problem(&self, source: Name, target: Name) -> Option<String> {
        if self.catalog.kind(target) == "Unknown" {
            return Some(format!("The dependency {target} no longer exists."));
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

    fn path_to(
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

    pub fn begin_refresh(&mut self, name: Name) -> Option<&Request> {
        let doc = self.catalog.document(name);
        if doc.external_source.is_some()
            || doc.kind == "Unknown"
            || self.entity_problem(name).is_some()
            || self
                .refreshes
                .get(name)
                .is_some_and(|r| matches!(r.phase, Phase::Running | Phase::Review))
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
        let mut package_changes = HashMap::new();
        if !files.is_empty() {
            let paths: HashSet<_> = files.iter().map(|s| s.file).collect();
            for (&path, changes) in &self.changes {
                if paths.contains(self.catalog.file_key(path)) {
                    package_changes.insert(path, changes.clone());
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
        for target in doc.candidates() {
            let original = self.catalog.document(target);
            let recorded = self.reference(doc, original, true);
            if recorded.is_some() {
                let current = self.current(original);
                dependencies.push((target, current.version));
                comparison.push(Dependency {
                    target: current,
                    recorded,
                    proposed: Some(current.version),
                });
                if let Some(change) = self.changes.get_mut(target) {
                    change.pinned = true;
                }
            } else if doc.initial_version(original, true).is_some() {
                baseline.dependencies.insert(target, None);
            }
        }
        let refresh = self.refreshes.entry(name).or_default();
        refresh.submit();
        refresh.dependencies = comparison;
        refresh.dismissed = false;
        refresh.request = Request {
            name,
            attempt: refresh.request.attempt + 1,
            retry_reason: refresh.blocked.take(),
            feedback: refresh.feedback.clone(),
            content,
            source,
            files,
            catalog: self.catalog.clone(),
            package_changes,
            dependencies,
            baseline,
        };
        refresh.report = Report::default();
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
        let count = refresh.request.feedback.len();
        match outcome {
            Outcome::Success(report) => {
                refresh.feedback.drain(..count);
                refresh.phase = Phase::Review;
                refresh.report = report;
            }
            Outcome::Failure { report, addressed } => {
                for index in (0..count).rev() {
                    if addressed.contains(&index) {
                        refresh.feedback.remove(index);
                    }
                }
                refresh.phase = Phase::Failed;
                refresh.report = report;
            }
        }
        for edit in &refresh.report.edits {
            match edit {
                Edit::AddDependency(target) => {
                    if refresh
                        .dependencies
                        .iter()
                        .any(|dep| dep.target.name == *target)
                    {
                        continue;
                    }
                    let doc = self.current(self.catalog.document(target));
                    refresh.dependencies.push(Dependency {
                        target: doc,
                        recorded: None,
                        proposed: Some(doc.version),
                    });
                    if let Some(change) = self.changes.get_mut(target) {
                        change.pinned = true;
                    }
                }
                Edit::RemoveDependency(target) => {
                    if let Some(dependency) = refresh
                        .dependencies
                        .iter_mut()
                        .find(|dep| dep.target.name == *target && dep.recorded.is_some())
                    {
                        dependency.proposed = None;
                    }
                }
                Edit::Content(..) | Edit::Source(_) | Edit::Package(_) => {}
            }
        }
        self.refreshes.insert(name, refresh);
    }

    fn approval_problem(&self, name: Name, refresh: &Refresh) -> Option<String> {
        if let Some(problem) = self.entity_problem(name) {
            return Some(problem);
        }
        if !refresh.report.edits.is_empty() && self.content(name) != refresh.request.content {
            return Some(
                "The saved content changed during this refresh. Retry to use the saved version."
                    .into(),
            );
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
            return self.apply_package(name, &refresh.request, package);
        }
        let Some(text) = refresh.report.source() else {
            return Ok(());
        };
        let (Some(view), Some(original)) =
            (self.catalog.source_view(name), &refresh.request.source)
        else {
            return Err("This entity has no editable source.");
        };
        if (view.snapshot)(self, name).text != original.text {
            return Err("The source changed during this refresh. Retry with the saved version.");
        }
        (view.save)(self, name, text)
    }

    // Validate every file in isolation from the branch. A bad last file must leave
    // earlier files, new declarations, and saved revisions untouched.
    fn apply_package(
        &mut self,
        name: Name,
        request: &Request,
        proposal: &PackageEdit,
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
            let current = self
                .catalog
                .source_view(file)
                .map(|view| (view.snapshot)(self, file));
            if before.map(|s| &s.text) != current.as_ref().map(|s| &s.text) {
                return Err("A file changed during this refresh. Retry with the saved version.");
            }
            if before.is_some() && self.catalog.parent(file) != Some(name) {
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
            (&self.catalog, &staged.catalog),
            (&staged.catalog, &self.catalog),
        ] {
            if from.entries.iter().any(|&path| {
                let key = from.key(path);
                to.path(key) != Some(path) && !paths.contains(from.file_key(key))
            }) {
                return Err("The package contains changes outside the reviewed files.");
            }
        }
        // A removed declaration can belong to a file that is still present.
        let keep = |key| self.catalog.path(key).is_none() || staged.catalog.path(key).is_some();
        staged.changes.retain(|&key, _| keep(key));
        self.refreshes.retain(|&key, _| keep(key));
        self.autonomy.retain(|&key, _| keep(key));
        self.catalog = staged.catalog;
        self.changes = staged.changes;
        Ok(())
    }

    /// Check the entire proposal before writing any field or recording the baseline.
    pub fn approve_refresh(&mut self, name: Name, automatic: bool) {
        let Some(refresh) = self
            .refreshes
            .get(name)
            .filter(|r| r.phase == Phase::Review)
        else {
            return;
        };
        if self.unsaved(self.catalog.file_key(name))
            || refresh.report.edited_files().any(|file| self.unsaved(file))
        {
            return;
        }
        let problem = self.approval_problem(name, refresh);
        let mut refresh = self.refreshes.remove(name).unwrap();
        refresh.automatic = automatic;
        let problem =
            problem.or_else(|| self.apply_source(name, &refresh).err().map(str::to_owned));
        if let Some(problem) = problem {
            refresh.phase = Phase::Blocked;
            refresh.blocked = Some(problem);
        } else {
            let doc = self.catalog.document(name);
            let mut baseline = std::mem::take(&mut refresh.request.baseline);
            for dep in &mut refresh.dependencies {
                let target = dep.target.name;
                let original = self.catalog.document(target);
                // Editing a declaration also advances its own source file.
                if refresh.report.source().is_some()
                    && dep.proposed.is_some()
                    && target == self.catalog.file_key(name)
                {
                    dep.proposed = Some(self.current(original).version);
                }
                if self.reference(doc, original, true) == dep.recorded {
                    self.set_dependency(name, target, dep.proposed);
                }
                if dep.proposed != doc.initial_version(original, true) {
                    baseline.dependencies.insert(target, dep.proposed);
                } else {
                    baseline.dependencies.remove(target);
                }
            }
            for edit in &refresh.report.edits {
                if let Edit::Content(field, value) = edit {
                    self.change(name, Group::Content, field, value.clone());
                }
            }
            self.changes.entry(name).or_default().baseline = baseline;
            self.save(name);
            refresh.phase = Phase::Approved;
            self.propagation.approved(name);
        }
        self.refreshes.insert(name, refresh);
    }
}
