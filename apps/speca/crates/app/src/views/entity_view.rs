mod children;
pub mod comments;
mod display;
mod inputs;
mod layout;
mod markdown;
pub mod refresh;
pub use super::child_actions::{ChildDialog, ChildName, IncomingReference};
pub use children::{Child, Children};
pub use display::{FieldRow, field_group};
pub use layout::{EntityHeader, EntityView, page};
pub use markdown::plain_text;
pub use refresh::{ReviewMode, source_diff};

use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Duration,
};

use super::{entity_types, window_layout::open_file};
use crate::{
    WorkspaceScreen,
    entities::{Catalog, file_name},
    models::{
        fields::{self, Field, Kind},
        inspector::{Group, Inspector},
    },
    session::FileState,
};
use components::{Theme, UiText};
use gpui::{
    AnyElement, Context, Div, FocusHandle, Role, ScrollHandle, Stateful, Window, div, prelude::*,
    px, relative,
};
use inputs::InputValue;
use layout::HeaderAction;
use serde_json::Value;

#[derive(Default)]
pub struct EntityState {
    custom: HashMap<(&'static str, std::any::TypeId), gpui::AnyEntity>,
    drafts: HashMap<DraftKey, Draft>,
    incomplete: HashSet<(DraftKey, usize)>,
    expanded_briefs: HashSet<&'static str>,
    collapsed: HashSet<(&'static str, &'static str)>,
    scroll: HashMap<&'static str, ScrollHandle>,
    highlight: Option<FieldHighlight>,
    item_focus: HashMap<(&'static str, Option<usize>), FocusHandle>,
}

struct FieldHighlight {
    entity: &'static str,
    group: Group,
    field: &'static str,
    reveal: Cell<Option<ScrollHandle>>,
    bottom_inset: f32,
    _timer: gpui::Task<()>,
}

impl EntityState {
    pub(super) fn reveal_field(
        &mut self,
        path: &'static str,
        entity: &'static str,
        (group, field): (Group, &'static str),
        bottom_inset: f32,
        cx: &mut Context<Self>,
    ) {
        if group == Group::Brief {
            self.show_brief(path);
        }
        let scroll = self.scroll.entry(path).or_default().clone();
        self.highlight = Some(FieldHighlight {
            entity,
            group,
            field,
            reveal: Cell::new(Some(scroll)),
            bottom_inset,
            _timer: cx.spawn(async move |editor, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1500))
                    .await;
                let _ = editor.update(cx, |editor, cx| {
                    editor.highlight = None;
                    cx.notify();
                });
            }),
        });
    }

    pub(crate) fn scroll_to_top(&mut self, path: &'static str) {
        self.scroll
            .entry(path)
            .or_default()
            .set_offset(gpui::Point::default());
    }

    pub fn reveal_children(&mut self, path: &'static str) {
        self.scroll.entry(path).or_default().scroll_to_bottom();
    }

    pub(crate) fn show_brief(&mut self, path: &'static str) {
        self.expanded_briefs.insert(path);
    }

    pub(crate) fn after_delete(&mut self, catalog: &Catalog) {
        self.drafts.retain(|&(key, _, _), draft| {
            catalog.path(key).is_some() && !matches!(draft.field.kind, Kind::Entity(_))
        });
        self.incomplete
            .retain(|((key, _, _), _)| catalog.path(key).is_some());
        self.custom
            .retain(|(key, _), _| catalog.path(key).is_some());
    }

    pub(crate) fn reload_types(&mut self, catalog: &Catalog, types: &[&str]) {
        self.drafts
            .retain(|&(name, _, _), _| !types.contains(&catalog.kind(name)));
    }

    pub(crate) fn reload_content(&mut self, name: &'static str) {
        self.drafts
            .retain(|&(entity, group, _), _| entity != name || group != Group::Content);
    }

    pub(crate) fn has_incomplete_input(&self) -> bool {
        !self.incomplete.is_empty()
    }

    pub(crate) fn file_incomplete(&self, catalog: &Catalog, file: &'static str) -> bool {
        self.incomplete
            .iter()
            .any(|((entity, _, _), _)| catalog.file_key(entity) == file)
    }

    /// Partial input stays in its editor until it can be represented in the model.
    pub fn set_incomplete(&mut self, key: DraftKey, index: usize, incomplete: bool) {
        if incomplete {
            self.incomplete.insert((key, index));
        } else {
            self.incomplete.remove(&(key, index));
        }
    }

    /// Keep a custom view's state with its branch while other tabs are visible.
    pub fn view_state<T: Default + 'static>(
        &mut self,
        entity: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Entity<T> {
        self.custom
            .entry((entity, std::any::TypeId::of::<T>()))
            .or_insert_with(|| cx.new(|_| T::default()).into_any())
            .clone()
            .downcast::<T>()
            .unwrap()
    }

    pub fn item_focus(
        &mut self,
        entity: &'static str,
        index: Option<usize>,
        cx: &mut Context<Self>,
    ) -> FocusHandle {
        self.item_focus
            .entry((entity, index))
            .or_insert_with(|| cx.focus_handle().tab_index(0).tab_stop(true))
            .clone()
    }

    pub fn collapsed(&self, path: &'static str, section: &'static str) -> bool {
        self.collapsed.contains(&(path, section))
    }

    pub fn set_collapsed(&mut self, path: &'static str, section: &'static str, collapsed: bool) {
        if collapsed {
            self.collapsed.insert((path, section));
        } else {
            self.collapsed.remove(&(path, section));
        }
    }
}

type DraftKey = (&'static str, Group, &'static str);

#[derive(Clone)]
struct Draft {
    entity: &'static str,
    field: Field,
    focus: FocusHandle,
    cursor: Option<usize>,
    value: InputValue,
    empty: bool,
}

impl Draft {
    fn load(
        g: &WorkspaceScreen,
        entity: &'static str,
        field: Field,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Self {
        let session = g.session();
        session.editor.update(cx, |state, cx| {
            let model = session.inspector.read(cx);
            let current = model.value(entity, field.group, field.name).cloned();
            let draft = state
                .drafts
                .entry((entity, field.group, field.name))
                .or_insert_with(|| Self::new(entity, field, current.clone(), cx));
            // A custom editor can also change the brief by saving its source.
            if field.group == Group::Brief
                && matches!(field.kind, Kind::Markdown)
                && g.sidebar.catalog.custom_entity(entity).is_some()
                && let Some(value) = current.as_ref().and_then(Value::as_str)
                && let InputValue::Text(text) = &mut draft.value
                && text != value
            {
                *text = value.to_owned();
                draft.cursor = None;
            }
            draft.clone()
        })
    }

    fn new(
        entity: &'static str,
        field: Field,
        original: Option<Value>,
        cx: &mut Context<EntityState>,
    ) -> Self {
        Self {
            entity,
            field,
            focus: cx.focus_handle().tab_index(0).tab_stop(matches!(
                field.kind,
                Kind::Text | Kind::Number | Kind::Markdown | Kind::Boolean
            )),
            cursor: None,
            value: InputValue::new(field.kind, original.as_ref()),
            empty: field.optional && original.as_ref().is_some_and(Value::is_null),
        }
    }

    fn update(
        g: &mut WorkspaceScreen,
        key: DraftKey,
        cx: &mut Context<WorkspaceScreen>,
        apply: impl FnOnce(&mut Self),
    ) {
        if !g.can_edit(key.0, cx) {
            return;
        }
        let change = g.session().editor.update(cx, |view, _| {
            let draft = view.drafts.get_mut(&key)?;
            draft.cursor = None;
            apply(draft);
            let result = draft.result(&g.sidebar.catalog);
            view.set_incomplete(key, 0, result.is_err());
            result.ok()
        });
        if let Some(value) = change {
            let (entity, group, name) = key;
            g.session().inspector.update(cx, |model, _| {
                model.change(entity, group, name, value);
                if group == Group::Brief
                    && let Some(ty) = model.catalog().custom_entity(entity)
                {
                    (ty.brief_changed)(model, entity);
                }
            });
        }
        cx.notify();
    }

    fn key(&self) -> DraftKey {
        (self.entity, self.field.group, self.field.name)
    }

    fn result(&self, catalog: &Catalog) -> Result<Value, String> {
        if self.empty {
            return Ok(Value::Null);
        }
        self.value.parse(self.field.kind, catalog)
    }
}

/// Custom views share edits with the standard brief and content editors.
pub fn field_input(
    g: &WorkspaceScreen,
    entity: &'static str,
    field: Field,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    if !g.can_edit(entity, cx) {
        let value = g
            .session()
            .inspector
            .read(cx)
            .value(entity, field.group, field.name);
        return display::preview(field.kind, value.unwrap_or(&Value::Null), g.theme)
            .into_any_element();
    }
    let draft = Draft::load(g, entity, field, cx);
    window.with_element_namespace((entity.into(), field.name), |window| {
        draft
            .editor(&g.sidebar.catalog, cx)
            .render(g.theme, window, cx)
    })
}

pub fn inline_description<const MULTILINE: bool>(
    g: &WorkspaceScreen,
    entity: &'static str,
    field: Field,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    if !g.can_edit(entity, cx) {
        let value = g
            .session()
            .inspector
            .read(cx)
            .value(entity, field.group, field.name);
        return div()
            .id(("description".into(), entity))
            .meta_text()
            .text_color(g.theme.muted_foreground)
            .child(value.and_then(Value::as_str).unwrap_or_default().to_owned());
    }
    let draft = Draft::load(g, entity, field, cx);
    let key = draft.key();
    let t = g.theme;
    let InputValue::Text(value) = draft.value else {
        unreachable!("Expected a text field")
    };
    let focus = g
        .session()
        .editor
        .update(cx, |state, cx| state.item_focus(entity, None, cx));
    let focused = focus.is_focused(window);
    let mut input_theme = t;
    if !focused {
        input_theme.foreground = t.muted_foreground;
    }
    components::TextInput::<MULTILINE>::new(("description".into(), entity), value)
        .bordered(false)
        .focus_handle(&focus)
        .placeholder("Add brief")
        .on_change(cx.listener(move |g, value: &String, _, cx| {
            Draft::update(g, key, cx, |draft| {
                draft.value = InputValue::Text(value.clone())
            });
        }))
        .render(input_theme, window, cx)
        .aria_label(format!("Description for {}", file_name(entity)))
        .debug_selector(move || format!("description-{entity}"))
        .px(px(5.))
        .when_else(MULTILINE, |s| s.py_0().min_h_0(), |s| s.h(px(20.)))
        .rounded(px(4.))
        .meta_text()
        .hover(|s| s.bg(t.muted))
        .when(focused, |s| s.bg(t.muted).shadow(vec![t.focus_ring(0.35)]))
}

fn column() -> Div {
    div().flex().flex_col().flex_none().min_w_0()
}

// Keep the target above the floating chat control, even on a short screen.
fn reveal_row(row: Div, scroll: ScrollHandle, bottom_inset: f32) -> Div {
    row.on_children_prepainted(move |children, window, _| {
        let (Some(first), Some(last)) = (children.first(), children.last()) else {
            return;
        };
        let viewport = scroll.bounds();
        let top = viewport.top() + px(6.);
        let bottom = viewport.bottom() - px(bottom_inset.max(48.));
        let delta = if first.top() < top || last.bottom() - first.top() > bottom - top {
            top - first.top()
        } else if last.bottom() > bottom {
            bottom - last.bottom()
        } else {
            return;
        };
        let mut offset = scroll.offset();
        offset.y += delta;
        scroll.set_offset(offset);
        window.on_next_frame(|window, _| window.refresh());
    })
}

pub(crate) fn panel(
    g: &WorkspaceScreen,
    path: &'static str,
    bottom_inset: f32,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let session = g.session();
    if let Some((id, scroll, content)) = super::window_layout::result_page(g, path, window, cx) {
        return document(("result", id), t, &scroll)
            .debug_selector(move || format!("result-{id}"))
            .aria_label(format!("Action result {id}"))
            .child(page_content(bottom_inset).child(content))
            .into_any_element();
    }
    let catalog = &g.sidebar.catalog;
    let name = catalog.key(path);
    let external = catalog.document(name).external_source;
    let editable = g.can_edit(name, cx);
    let expanded = external.is_none() && session.editor.read(cx).expanded_briefs.contains(path);
    let scroll = session
        .editor
        .update(cx, |state, _| state.scroll.entry(path).or_default().clone());
    window.with_element_namespace(("entity".into(), path), |window| {
        let fields = if external.is_some() {
            Vec::new()
        } else {
            fields::values(name, session.inspector.read(cx))
        };
        let has_brief = fields.iter().any(|(field, _)| field.group == Group::Brief);
        let state = session.file_state(path, cx);
        let can_refresh = g.refresher.is_some() && editable && catalog.kind(name) != "Unknown";
        let parent = if catalog.kind(name) == "Entity type" && !catalog.library.root.is_empty() {
            Some(catalog.library.root)
        } else {
            catalog.parent(path)
        };
        let label = catalog.label(path);
        let header = EntityHeader {
            external_source: external,
            brief_expanded: has_brief.then_some(expanded),
            parent: parent.map(|path| {
                if path == "brief.md" {
                    "Workspace".into()
                } else {
                    catalog.label(path)
                }
            }),
            save_enabled: (state.unsaved() && editable).then_some(state == FileState::Unsaved),
        };
        let comments = comments::button(g, name, window, cx);
        let refresh = can_refresh.then(|| refresh::button(g, name, cx));
        let on_action = cx.listener(move |g, action: &HeaderAction, _, cx| match *action {
            HeaderAction::ShowBrief(open) => {
                g.session().editor.update(cx, |view, _| {
                    if open {
                        view.show_brief(path);
                    } else {
                        view.expanded_briefs.remove(path);
                    }
                });
                cx.notify();
            }
            HeaderAction::Save => g.save_file(path, cx),
            HeaderAction::OpenParent => {
                if let Some(parent) = parent {
                    open_file(g, parent, cx)
                }
            }
        });
        let mut children = Vec::new();
        let content = if path == catalog.library.root {
            Some(entity_types::packages(g, cx).into_any_element())
        } else if catalog.kind(name) == "Entity type" {
            Some(entity_types::definition(name, g, cx).into_any_element())
        } else if let Some(ty) = catalog.custom_entity(name) {
            Some(components::selection::field(file_name(path), || {
                (ty.render)(g, path, window, cx)
            }))
        } else {
            let content = display::group(name, Group::Content, &fields, editable, g, window, cx);
            children = children::tables(path, bottom_inset, g, window, cx)
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect();
            content.map(IntoElement::into_any_element)
        };
        let brief = if expanded {
            display::group(name, Group::Brief, &fields, editable, g, window, cx)
                .map(IntoElement::into_any_element)
        } else {
            None
        };
        EntityView {
            header: header
                .render_with(
                    label.clone(),
                    comments,
                    refresh,
                    Some(Rc::new(on_action)),
                    t,
                )
                .into_any_element(),
            brief,
            content,
            children,
        }
        .render(path, label, bottom_inset, Some(&scroll), t)
        .into_any_element()
    })
}

fn page_content(bottom_inset: f32) -> Div {
    column()
        .w_full()
        .max_w(px(840.))
        .pt(px(14.))
        .pb(px(36. + bottom_inset))
        .gap(px(14.))
}

fn document<'a>(
    id: impl Into<gpui::ElementId>,
    t: Theme,
    scroll: impl Into<Option<&'a ScrollHandle>>,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Document)
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .bg(t.background)
        .text_color(t.foreground)
        .ui_text()
        .px(relative(0.045))
        .overflow_y_scroll()
        .when_some(scroll.into(), |s, scroll| s.track_scroll(scroll))
}
