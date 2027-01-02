use crate::{Catalog, Gallery, Section, Story};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Branch {
    Group(&'static str),
    Story(&'static str),
}

pub(super) enum Row<C: Catalog> {
    Group(&'static str),
    Story {
        story: &'static Story<C>,
        depth: usize,
        expanded: Option<bool>,
    },
}

pub(crate) struct Tree<C: Catalog> {
    parents: HashMap<&'static str, &'static Story<C>>,
    nodes: Vec<Node<C>>,
}

struct Node<C: Catalog> {
    story: &'static Story<C>,
    group: &'static str,
    depth: usize,
    branch: bool,
}

impl<C: Catalog> Tree<C> {
    fn new() -> Self {
        // A second distinct consumer makes a story shared, even across sections.
        let mut owners = HashMap::new();
        for parent in C::STORIES {
            for &name in parent.uses {
                let owner = owners.entry(name).or_insert(Some(parent));
                if owner.is_some_and(|s| s.name != parent.name) {
                    *owner = None;
                }
            }
        }

        let mut tree = Self {
            parents: HashMap::new(),
            nodes: Vec::with_capacity(C::STORIES.len()),
        };
        let mut children = HashMap::<_, Vec<_>>::new();
        // Insert in catalog order. Skip an edge that would hide a cycle.
        for story in C::STORIES {
            let Some(&Some(parent)) = owners.get(story.name) else {
                continue;
            };
            if parent.section != story.section || tree.lineage(parent).any(|s| s.name == story.name)
            {
                continue;
            }
            tree.parents.insert(story.name, parent);
            children.entry(parent.name).or_default().push(story);
        }

        // The entire subtree belongs to its root's group, including in search.
        let mut stack = C::STORIES
            .iter()
            .rev()
            .filter(|s| !tree.parents.contains_key(s.name))
            .map(|s| (s, s.group_label(), 0))
            .collect::<Vec<_>>();
        while let Some((story, group, depth)) = stack.pop() {
            let nested = children.remove(story.name);
            tree.nodes.push(Node {
                story,
                group,
                depth,
                branch: nested.is_some(),
            });
            if let Some(nested) = nested {
                stack.extend(nested.into_iter().rev().map(|s| (s, group, depth + 1)));
            }
        }
        tree
    }

    fn lineage(&self, story: &'static Story<C>) -> impl Iterator<Item = &'static Story<C>> {
        std::iter::successors(Some(story), |s| self.parents.get(s.name).copied())
    }
}

impl<C: Catalog> Gallery<C> {
    pub(super) fn first_story(
        &self,
        section: Section,
        changed_only: bool,
    ) -> Option<&'static Story<C>> {
        self.tree
            .get_or_init(Tree::new)
            .nodes
            .iter()
            .map(|n| n.story)
            .find(|s| {
                s.section == section && (!changed_only || self.changes.reason(s.name).is_some())
            })
    }

    fn matches_scope(&self, node: &Node<C>) -> bool {
        if self.query.is_empty() {
            node.story.section == self.section()
        } else {
            node.story.matches_in_group(&self.query, node.group)
        }
    }

    pub(super) fn counts(&self, section: Option<Section>) -> (usize, usize) {
        let mut total = 0;
        let mut changed = 0;
        for node in &self.tree.get_or_init(Tree::new).nodes {
            if section.map_or_else(|| self.matches_scope(node), |s| s == node.story.section) {
                total += 1;
                changed += usize::from(self.changes.reason(node.story.name).is_some());
            }
        }
        (total, changed)
    }

    pub(crate) fn story_path(&self) -> Vec<&'static str> {
        let mut path = Vec::new();
        let mut root = self.story.definition;
        for story in self.tree.get_or_init(Tree::new).lineage(root) {
            path.push(story.name);
            root = story;
        }
        if root.group != root.section.name() {
            path.push(root.group);
        }
        path.reverse();
        path
    }

    pub(super) fn expand_ancestors(&mut self, story: &'static Story<C>) {
        let mut root = story;
        for parent in self.tree.get_or_init(Tree::new).lineage(story).skip(1) {
            self.collapsed.remove(&Branch::Story(parent.name));
            root = parent;
        }
        self.collapsed.remove(&Branch::Group(root.group_label()));
    }

    // Scrolling and keyboard selection use the same rows as the sidebar.
    pub(super) fn story_rows(&self) -> Vec<Row<C>> {
        let tree = self.tree.get_or_init(Tree::new);
        let searching = !self.query.is_empty();
        let filtered = searching || self.changed_only;
        let mut rows = Vec::new();
        let mut previous_group = None;
        let mut collapsed_depth = None;
        for node in &tree.nodes {
            let Node {
                story,
                group,
                depth,
                branch,
            } = *node;
            if !self.matches_scope(node)
                || (self.changed_only && self.changes.reason(story.name).is_none())
                || collapsed_depth.is_some_and(|parent| depth > parent)
            {
                continue;
            }
            if previous_group != Some(group) {
                previous_group = Some(group);
                if searching || group != self.section().name() {
                    rows.push(Row::Group(group));
                }
            }
            if !filtered && self.collapsed.contains(&Branch::Group(group)) {
                continue;
            }

            // Show every match, even inside a collapsed branch.
            let expanded =
                (!filtered && branch).then(|| !self.collapsed.contains(&Branch::Story(story.name)));
            collapsed_depth = (expanded == Some(false)).then_some(depth);
            rows.push(Row::Story {
                story,
                depth: if filtered { 0 } else { depth },
                expanded,
            });
        }
        rows
    }
}
