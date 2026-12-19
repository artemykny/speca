mod children;
mod display;
mod fields;
mod inputs;
mod markdown;
mod sample;

use std::collections::{HashMap, HashSet};

use super::{
    left_sidebar::{ENTRIES, SelectFile, file_name},
    right_sidebar::{Group, Inspector},
};
use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{Button, ButtonSize, ButtonVariant, Collapsible, FieldSet, Icon, Theme, UiText};
use fields::{Field, Kind};
use gpui::{
    AnyElement, Context, Div, FocusHandle, FontWeight, Role, Stateful, Window, div, prelude::*, px,
    relative,
};
use inputs::InputValue;
use serde_json::Value;

pub(super) const STORY: Story = Story::page(
    Section::Patterns,
    "Entity view",
    Icon::FileText,
    "Click a field to edit it in place. Reset restores the sample values.",
    render,
)
.cases(&[
    "Screen",
    "Feature",
    "Folder",
    "Entity type",
    "Invalid fields",
]);

#[derive(Default)]
struct View {
    path: Option<&'static str>,
    drafts: HashMap<DraftKey, Draft>,
    expanded_briefs: HashSet<&'static str>,
    collapsed_tables: HashSet<(&'static str, &'static str)>,
}

type DraftKey = (&'static str, Group, &'static str);

#[derive(Clone)]
struct Draft {
    entity: &'static str,
    field: Field,
    original: Option<Value>,
    focus: FocusHandle,
    cursor: Option<usize>,
    value: InputValue,
    empty: bool,
}

impl Draft {
    fn new(
        entity: &'static str,
        field: Field,
        original: Option<Value>,
        cx: &mut Context<View>,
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
            original,
        }
    }

    fn update(
        g: &mut Gallery,
        key: DraftKey,
        cx: &mut Context<Gallery>,
        apply: impl FnOnce(&mut Self),
    ) {
        let change = g.story.state::<View>(cx).update(cx, |view, _| {
            let draft = view.drafts.get_mut(&key)?;
            draft.cursor = None;
            apply(draft);
            let value = draft.result().ok()?;
            Some((draft.original.as_ref() == Some(&value), value))
        });
        if let Some((original, value)) = change {
            let (entity, group, name) = key;
            g.story.state::<Inspector>(cx).update(cx, |model, _| {
                if original {
                    model.revert(entity, group, name);
                } else {
                    model.change(entity, group, name, value);
                }
            });
        }
        cx.notify();
    }

    fn key(&self) -> DraftKey {
        (self.entity, self.field.group, self.field.name)
    }

    fn result(&self) -> Result<Value, String> {
        if self.empty {
            return Ok(Value::Null);
        }
        self.value.parse(self.field.kind)
    }
}

pub(super) fn agent_summary(g: &Gallery, path: &'static str, cx: &mut Context<Gallery>) -> String {
    let name = file_name(path);
    let data = g.story.state::<Inspector>(cx);
    let fields = sample::fields(name, data.read(cx));
    let mut lines = Vec::new();
    for (field, value) in fields {
        if let (Kind::Markdown, Some(Value::String(text))) = (field.kind, value)
            && !text.trim().is_empty()
        {
            let paragraph = text.trim().split("\n\n").next().unwrap_or_default();
            lines.push(markdown::Document::new(paragraph, g.theme).text);
        }
    }
    if lines.is_empty() {
        return format!("{name} has no brief or content to summarize.");
    }
    lines.join("\n\n")
}

pub(super) fn invalid_reason(
    g: &Gallery,
    name: &'static str,
    cx: &mut Context<Gallery>,
) -> Option<String> {
    let data = g.story.state::<Inspector>(cx);
    let fields = sample::fields(name, data.read(cx));
    first_problem(&fields)
}

fn first_problem(fields: &[(Field, Option<Value>)]) -> Option<String> {
    fields.iter().find_map(|(field, value)| {
        let reason = field.problem(value.as_ref())?;
        Some(format!(
            "{} / {}. {reason}",
            field.group.label(),
            field.name
        ))
    })
}

fn render(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let path = g.story.state::<View>(cx).read(cx).path.unwrap_or(
        [
            "Design/Payment form",
            "Product/Checkout",
            "Design/",
            "Entity types/Screen",
            "Design/Cart drawer",
        ][g.story.case],
    );
    panel(
        g,
        path,
        |g, path, cx| {
            g.story
                .state::<View>(cx)
                .update(cx, |view, _| view.path = Some(path));
            g.story.log(format!("Opened {path}"));
            cx.notify();
        },
        0.,
        window,
        cx,
    )
}

fn parent(path: &'static str) -> Option<&'static str> {
    if path == "brief.md" {
        return None;
    }
    let Some((parent, _)) = path.trim_end_matches('/').rsplit_once('/') else {
        return Some("brief.md");
    };
    ENTRIES
        .iter()
        .copied()
        .find(|entry| entry.trim_end_matches('/') == parent)
}

fn column() -> Div {
    div().flex().flex_col().flex_none().min_w_0()
}

fn heading(label: &'static str) -> Div {
    div()
        .heading_text()
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}

fn section(label: &'static str, t: Theme) -> Stateful<Div> {
    FieldSet::group(label, label)
        .flex_none()
        .border_t_1()
        .border_color(t.border.opacity(0.75))
        .pt(px(18.))
        .gap(px(9.))
}

fn brief_toggle(
    path: &'static str,
    expanded: bool,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    Collapsible::new("brief", "Brief", expanded)
        .on_change(cx.listener(move |g, open: &bool, _, cx| {
            g.story.state::<View>(cx).update(cx, |view, _| {
                if *open {
                    view.expanded_briefs.insert(path);
                } else {
                    view.expanded_briefs.remove(path);
                }
            });
            cx.notify();
        }))
        .render_compact_trigger(t)
        .debug_selector(|| "toggle-brief".into())
        .text_size(px(13.))
        .text_color(if expanded {
            t.foreground
        } else {
            t.muted_foreground
        })
        .gap(px(4.))
        .ml(px(-6.))
}

pub(super) fn panel(
    g: &Gallery,
    path: &'static str,
    open: SelectFile,
    bottom_inset: f32,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let name = file_name(path);
    let t = g.theme;
    let view = g.story.state::<View>(cx);
    let expanded = view.read(cx).expanded_briefs.contains(path);
    let data = g.story.state::<Inspector>(cx);
    let id = ("entity".into(), path);
    window.with_element_namespace(id.clone(), |window| {
        let fields = sample::fields(name, data.read(cx));
        let has_brief = fields.iter().any(|(field, _)| field.group == Group::Brief);
        let actions = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(has_brief, |s| s.child(brief_toggle(path, expanded, t, cx)))
            .when_some(parent(path), |s, parent| {
                let label = if parent == "brief.md" {
                    "Workspace"
                } else {
                    file_name(parent)
                };
                s.child(
                    Button::new("parent", label)
                        .aria_label(format!("Open parent {label}"))
                        .icon(Icon::ArrowUp)
                        .icon_color(t.muted_foreground)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(move |g, _, _, cx| open(g, parent, cx)))
                        .render(t)
                        .debug_selector(|| "entity-parent".into())
                        .ml_auto()
                        .mr(px(-6.))
                        .h(px(26.))
                        .px(px(5.))
                        .gap(px(6.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(t.muted_foreground),
                )
            });
        let mut doc = column().gap(px(20.));
        if Inspector::kind(name) == "Entity type" {
            doc = doc.child(display::definition(name, t));
        } else {
            doc = doc
                .children(display::group(name, Group::Content, &fields, g, window, cx))
                .children(children::tables(path, open, g, cx));
        }
        let doc = column()
            .w_full()
            .max_w(px(840.))
            .pt(px(14.))
            .pb(px(36. + bottom_inset))
            .gap(px(14.))
            .child(actions)
            .when(expanded, |s| {
                s.children(
                    display::group(name, Group::Brief, &fields, g, window, cx)
                        .map(|brief| brief.pb(px(14.)).border_b_1().border_color(t.border)),
                )
            })
            .child(doc);
        div()
            .id(id)
            .debug_selector(move || format!("entity-{path}"))
            .role(Role::Document)
            .aria_label(name)
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(t.background)
            .text_color(t.foreground)
            .ui_text()
            .px(relative(0.045))
            .overflow_y_scroll()
            .child(doc)
            .into_any_element()
    })
}

#[cfg(all(test, debug_assertions))]
mod tests;
