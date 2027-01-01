#[derive(Clone, Copy)]
pub struct Change {
    pub path: &'static str,
    pub new_file: bool,
    pub staged: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Commit {
    pub subject: String,
    pub byline: &'static str,
    pub short_id: Option<&'static str>,
    pub files: Vec<&'static str>,
}

#[derive(Clone, Copy)]
pub struct RepositoryActions {
    pub commit: fn(&mut Repository, &str, bool) -> Option<usize>,
    pub merge: fn(&mut Repository, &Repository, String) -> Result<(), &'static str>,
    pub remove_worktree: fn(&Repository) -> Result<(), &'static str>,
}

#[derive(Default)]
pub struct Repository {
    pub changes: Vec<Change>,
    pub history: Vec<Commit>,
    pub actions: Option<RepositoryActions>,
}

impl Repository {
    pub(crate) fn fork(&self) -> Self {
        Self {
            history: self.history.clone(),
            actions: self.actions,
            changes: Vec::new(),
        }
    }

    pub(crate) fn set_staged(&mut self, path: Option<&str>, staged: bool) {
        for file in &mut self.changes {
            if path.is_none_or(|p| p == file.path) {
                file.staged = staged;
            }
        }
    }

    pub(crate) fn commit(&mut self, message: &str, all: bool) -> Option<usize> {
        (self.actions?.commit)(self, message, all)
    }

    pub(crate) fn merge(&mut self, source: &Self, subject: String) -> Result<(), &'static str> {
        let actions = self.actions.ok_or("This repository is unavailable.")?;
        (actions.merge)(self, source, subject)
    }

    pub(crate) fn remove_worktree(&mut self) -> Result<(), &'static str> {
        let actions = self.actions.ok_or("This repository is unavailable.")?;
        (actions.remove_worktree)(self)?;
        self.changes.clear();
        Ok(())
    }

    pub fn incoming<'a>(&'a self, source: &'a Self) -> impl Iterator<Item = &'a Commit> {
        source
            .history
            .iter()
            .filter(|commit| !self.history.contains(commit))
    }
}
