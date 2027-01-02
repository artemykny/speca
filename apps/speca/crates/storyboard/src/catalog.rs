use crate::{Catalog, Gallery, Symbol};
use gpui::{AnyElement, AnyEntity, App, AppContext, Context, Entity, Window};
use std::any::TypeId;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

/// A preview can take a generic [`crate::Host`] or the catalog's concrete gallery.
pub type RenderStory<C> = fn(&Gallery<C>, &mut Window, &mut Context<Gallery<C>>) -> AnyElement;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Foundations,
    Components,
    Views,
    Screens,
}

impl Section {
    pub const ALL: [Self; 4] = [
        Self::Foundations,
        Self::Components,
        Self::Views,
        Self::Screens,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Foundations => "Foundations",
            Self::Components => "Components",
            Self::Views => "Views",
            Self::Screens => "Screens",
        }
    }

    pub(crate) fn icon(self) -> Symbol {
        match self {
            Self::Foundations => Symbol::Colors,
            Self::Components => Symbol::Box,
            Self::Views => Symbol::Grid,
            Self::Screens => Symbol::Sidebar,
        }
    }
}

pub const fn composition_name(structure: bool) -> &'static str {
    if structure { "Structure" } else { "Composed" }
}

/// A catalog entry. Components render centered, other sections fill the preview.
pub struct Story<C: Catalog> {
    pub source_file: &'static str,
    pub section: Section,
    pub group: &'static str,
    pub name: &'static str,
    pub icon: C::Icon,
    pub description: &'static str,
    pub render: RenderStory<C>,
    pub composable: bool,
    pub cases: &'static [&'static str],
    pub controls: &'static [Control],
    pub full: bool,
    pub interactive: bool,
}

impl<C: Catalog> Story<C> {
    #[track_caller]
    const fn new(
        section: Section,
        name: &'static str,
        icon: C::Icon,
        description: &'static str,
        render: RenderStory<C>,
    ) -> Self {
        Self {
            source_file: std::panic::Location::caller().file(),
            section,
            group: section.name(),
            name,
            icon,
            description,
            render,
            composable: false,
            cases: &[],
            controls: &[],
            full: !matches!(section, Section::Components),
            interactive: matches!(section, Section::Components),
        }
    }

    #[track_caller]
    pub const fn foundation(
        name: &'static str,
        icon: C::Icon,
        description: &'static str,
        render: RenderStory<C>,
    ) -> Self {
        Self::new(Section::Foundations, name, icon, description, render)
    }

    #[track_caller]
    pub const fn component(
        name: &'static str,
        icon: C::Icon,
        description: &'static str,
        render: RenderStory<C>,
    ) -> Self {
        Self::new(Section::Components, name, icon, description, render)
    }

    #[track_caller]
    pub const fn view(
        name: &'static str,
        icon: C::Icon,
        description: &'static str,
        render: RenderStory<C>,
    ) -> Self {
        Self::new(Section::Views, name, icon, description, render)
    }

    #[track_caller]
    pub const fn screen(
        name: &'static str,
        icon: C::Icon,
        description: &'static str,
        render: RenderStory<C>,
    ) -> Self {
        Self::new(Section::Screens, name, icon, description, render)
    }

    pub const fn composable(mut self) -> Self {
        assert!(matches!(self.section, Section::Views));
        self.composable = true;
        self
    }

    /// The toolbar, committed catalog and visual scan use the same structure flags.
    pub fn modes(&self) -> &'static [bool] {
        if self.composable {
            &[true, false]
        } else {
            &[false]
        }
    }

    pub const fn group(mut self, name: &'static str) -> Self {
        self.group = name;
        self
    }

    pub const fn passive(mut self) -> Self {
        self.interactive = false;
        self
    }

    pub const fn cases(mut self, cases: &'static [&'static str]) -> Self {
        self.cases = cases;
        self
    }

    /// Show controls on the component's first case.
    pub const fn controls(mut self, controls: &'static [Control]) -> Self {
        self.controls = controls;
        self
    }

    pub fn group_label(&self) -> &'static str {
        if self.group == Section::Components.name() {
            "Basic components"
        } else {
            self.group
        }
    }

    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().replace(['-', '_'], " ").to_lowercase();
        [self.name, self.group_label(), self.section.name()]
            .iter()
            .any(|label| label.to_lowercase().contains(&query))
    }
}

/// The first argument names the control in the inspector and in [`crate::Host`].
#[derive(Clone, Copy)]
pub enum Control {
    /// Labels and the zero-based index of the default choice.
    Choice(&'static str, &'static [&'static str], usize),
    Toggle(&'static str, bool),
}

impl Control {
    pub fn initial(&self) -> (&'static str, usize) {
        match *self {
            Self::Choice(name, _, index) => (name, index),
            Self::Toggle(name, on) => (name, on.into()),
        }
    }
}

pub struct StoryState<C: Catalog> {
    pub definition: &'static Story<C>,
    pub case: usize,
    pub actions: VecDeque<String>,
    values: HashMap<&'static str, usize>,
    entities: RefCell<HashMap<TypeId, AnyEntity>>,
}

impl<C: Catalog> StoryState<C> {
    pub fn new(definition: &'static Story<C>, case: usize) -> Self {
        Self {
            definition,
            case,
            actions: VecDeque::new(),
            values: definition.controls.iter().map(Control::initial).collect(),
            entities: RefCell::default(),
        }
    }

    /// Preserve local control state until the case changes or the preview resets.
    pub fn state<T: Default + 'static>(&self, cx: &mut App) -> Entity<T> {
        self.state_with(cx, T::default)
    }

    pub fn state_with<T: 'static>(&self, cx: &mut App, init: impl FnOnce() -> T) -> Entity<T> {
        self.entities
            .borrow_mut()
            .entry(TypeId::of::<T>())
            .or_insert_with(|| cx.new(|_| init()).into_any())
            .clone()
            .downcast::<T>()
            .expect("story model stored by type")
    }

    pub fn value(&self, key: &'static str) -> usize {
        self.value_or(key, 0)
    }

    pub fn value_or(&self, key: &'static str, initial: usize) -> usize {
        self.values.get(key).copied().unwrap_or(initial)
    }

    pub fn enabled(&self, key: &'static str) -> bool {
        self.value(key) != 0
    }

    pub fn set(&mut self, key: &'static str, value: usize) {
        self.values.insert(key, value);
    }

    pub fn log(&mut self, message: impl Into<String>) {
        self.actions.push_front(message.into());
        self.actions.truncate(100);
    }
}
