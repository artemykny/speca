use super::{Edit, Group, Inspector, Name, Phase, Refresh, Value};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Resolution {
    Disk,
    Refresh,
}

#[derive(Clone, PartialEq)]
pub(crate) enum Version {
    Fields(HashMap<Name, Value>),
    Source(Option<String>),
}

#[derive(Clone, PartialEq)]
pub(crate) struct Conflict {
    pub file: Name,
    pub revision: usize,
    pub disk: Version,
    pub proposed: Version,
    pub resolution: Option<Resolution>,
}

impl Inspector {
    fn disk_version(&self, name: Name, file: Name, refresh: &Refresh) -> Version {
        if refresh.report.package().is_some() || refresh.report.source().is_some() {
            Version::Source(
                self.catalog
                    .source_view(file)
                    .map(|view| (view.snapshot)(self, file).text),
            )
        } else {
            Version::Fields(self.content(name))
        }
    }

    pub(super) fn conflicts(&self, name: Name, refresh: &Refresh) -> Vec<Conflict> {
        let mut conflicts = Vec::new();
        let mut compare = |file, original, proposed| {
            let disk = self.disk_version(name, file, refresh);
            if disk != original && disk != proposed {
                conflicts.push(Conflict {
                    file,
                    revision: 0,
                    disk,
                    proposed,
                    resolution: None,
                });
            }
        };
        let request = &refresh.request;
        if let Some(package) = refresh.report.package() {
            for edit in &package.files {
                let before = request.files.iter().find(|f| f.file == edit.path);
                compare(
                    edit.path,
                    Version::Source(before.map(|s| s.text.clone())),
                    Version::Source(edit.text.clone()),
                );
            }
        } else if let (Some(source), Some(edit)) = (&request.source, refresh.report.source()) {
            let file = source.file;
            let (before, after) = if file == name {
                (source.text.clone(), edit.to_owned())
            } else {
                // Project a declaration edit onto the file the Refresher actually read.
                let mut original = request.source_model(&request.catalog);
                let view = request.catalog.source_view(file).unwrap();
                let before = (view.snapshot)(&original, file).text;
                let declaration = request.catalog.source_view(name).unwrap();
                if (declaration.save)(&mut original, name, edit).is_err() {
                    // Invalid edits follow the normal approval error path.
                    return conflicts;
                }
                (before, (view.snapshot)(&original, file).text)
            };
            compare(
                file,
                Version::Source(Some(before)),
                Version::Source(Some(after)),
            );
        } else if refresh
            .report
            .edits
            .iter()
            .any(|e| matches!(e, Edit::Content(..)))
        {
            let mut fields = request.content.clone();
            for edit in &refresh.report.edits {
                if let Edit::Content(field, value) = edit {
                    fields.insert(field, value.clone());
                }
            }
            compare(
                self.catalog.file_key(name),
                Version::Fields(request.content.clone()),
                Version::Fields(fields),
            );
        }
        conflicts
    }

    /// A later save invalidates the displayed comparison, never the other file decisions.
    pub(in crate::models::inspector) fn update_conflict(&mut self, file: Name) {
        let changes: Vec<_> = self
            .refreshes
            .iter()
            .filter_map(|(&name, r)| {
                if r.phase != Phase::Conflict {
                    return None;
                }
                let index = r
                    .conflicts
                    .iter()
                    .position(|c| c.file == file && c.resolution.is_none())?;
                Some((name, index, self.disk_version(name, file, r)))
            })
            .collect();
        for (name, index, version) in changes {
            let conflict = &mut self.refreshes.get_mut(name).unwrap().conflicts[index];
            if conflict.disk != version {
                conflict.disk = version;
                conflict.revision += 1;
            }
        }
    }

    // For a single file the resolution itself is the user's decision. A package
    // still needs approval for the other edits before those can be published.
    pub(crate) fn check_saved_file(&mut self, name: Name) {
        let Some(r) = self.refreshes.get(name) else {
            return;
        };
        if r.phase != Phase::Review
            || r.report.package().is_some()
            || self.unsaved(self.catalog.file_key(name))
            || self.approval_problem(name, r).is_some()
        {
            return;
        }
        let conflicts = self.conflicts(name, r);
        if !conflicts.is_empty() {
            let r = self.refreshes.get_mut(name).unwrap();
            r.selected_revision = None;
            r.conflicts = conflicts;
            r.phase = Phase::Conflict;
            if self.propagation.includes(name) {
                self.propagation.expanded.insert(name);
            }
        }
    }

    pub(crate) fn resolve_conflict(&mut self, name: Name, file: Name, choice: Resolution) {
        let Some(r) = self
            .refreshes
            .get(name)
            .filter(|r| r.phase == Phase::Conflict)
        else {
            return;
        };
        let Some(index) = r
            .conflicts
            .iter()
            .position(|c| c.file == file && c.resolution.is_none())
        else {
            return;
        };
        if self.unsaved(file) || self.unsaved(self.catalog.file_key(name)) {
            return;
        }
        if self.disk_version(name, file, r) != r.conflicts[index].disk {
            self.update_conflict(file);
            return;
        }
        let mut r = self.refreshes.remove(name).unwrap();
        let result = if choice == Resolution::Refresh {
            self.accept_version(name, &r, &r.conflicts[index])
        } else {
            Ok(())
        };
        if let Err(problem) = result {
            r.phase = Phase::Blocked;
            r.blocked = Some(problem);
        } else {
            r.conflicts[index].resolution = Some(choice);
            if r.conflicts.iter().all(|c| c.resolution.is_some()) {
                self.complete_refresh(name, &mut r);
            }
        }
        self.refreshes.insert(name, r);
    }

    fn accept_version(
        &mut self,
        name: Name,
        r: &Refresh,
        conflict: &Conflict,
    ) -> Result<(), String> {
        if let Some(problem) = self.approval_problem(name, r) {
            return Err(problem);
        }
        if let Some(package) = r.report.package() {
            self.apply_package(name, &r.request, package, |file| file == conflict.file)?;
        } else if let Version::Fields(fields) = &conflict.proposed {
            for field in self.content(name).keys() {
                if !fields.contains_key(field) {
                    self.revert(name, Group::Content, field);
                }
            }
            for (&field, value) in fields {
                self.change(name, Group::Content, field, value.clone());
            }
        } else if let Version::Source(Some(text)) = &conflict.proposed {
            let view = self
                .catalog
                .source_view(conflict.file)
                .ok_or("Unknown source file.")?;
            (view.save)(self, conflict.file, text)?;
        }
        Ok(())
    }
}
