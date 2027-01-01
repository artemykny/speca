use std::collections::BTreeMap;

use gpui::SharedString;

type Refresh = (&'static str, &'static str);

#[derive(Clone)]
pub enum BranchError {
    Activation(&'static str),
    Removal {
        // After merging, removal only needs the source worktree.
        merged_into: Option<SharedString>,
        reason: &'static str,
    },
}

#[derive(Clone, Default)]
pub struct Branch {
    pub name: SharedString,
    pub active: bool,
    pub error: Option<BranchError>,
    pub tabs: &'static [&'static str],
    pub review: &'static [Refresh],
    pub completed: Option<Refresh>,
    pub waiting: &'static [Refresh],
}

impl Branch {
    pub fn new(name: impl Into<SharedString>, active: bool) -> Self {
        Self {
            name: name.into(),
            active,
            ..Self::default()
        }
    }
}

// Branch IDs stay unique because tabs, conversations and commits are keyed by ID.
pub struct Branches {
    pub primary: usize,
    pub local: BTreeMap<usize, Branch>,
    next_id: usize,
}

impl Branches {
    pub fn new(primary: usize, mut local: BTreeMap<usize, Branch>) -> Self {
        local
            .get_mut(&primary)
            .expect("Missing primary branch")
            .active = false;
        let next_id = local.keys().next_back().map_or(0, |id| id + 1);
        Self {
            primary,
            local,
            next_id,
        }
    }

    pub(crate) fn validate_name(name: &str) -> Result<(), &'static str> {
        if name.is_empty() {
            return Err("Enter a branch name.");
        }
        if name == "HEAD"
            || name.starts_with('-')
            || name.ends_with('.')
            || name.contains("..")
            || name.contains("@{")
            || name.contains(['~', '^', ':', '?', '*', '[', '\\'])
            || name.chars().any(|c| c.is_whitespace() || c.is_control())
            || name
                .split('/')
                .any(|p| p.is_empty() || p.starts_with('.') || p.ends_with(".lock"))
        {
            return Err("Enter a valid branch name.");
        }
        Ok(())
    }

    pub(crate) fn validate(&self, name: &str) -> Result<(), &'static str> {
        Self::validate_name(name)?;
        for branch in self.local.values() {
            let other = branch.name.as_ref();
            if name == other {
                return Err("This branch already exists.");
            }
            if name.strip_prefix(other).is_some_and(|s| s.starts_with('/'))
                || other.strip_prefix(name).is_some_and(|s| s.starts_with('/'))
            {
                return Err("This name conflicts with another branch.");
            }
        }
        Ok(())
    }

    pub(crate) fn add(&mut self, branch: Branch) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.local.insert(id, branch);
        id
    }
}
