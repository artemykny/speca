mod children;
mod display;
mod fields;
mod inputs;
mod markdown;
mod sample;

use std::collections::HashSet;

use super::{
    left_sidebar::{self, ENTRIES, SelectFile, file_name},
    right_sidebar::{Group, Inspector},
};
use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{Button, ButtonSize, ButtonVariant, Checkbox, Dialog, DialogAction, Icon, Theme};
use fields::{Field, Kind};
use gpui::{
    AnyElement, Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, relative,
};
use inputs::InputValue;
use serde_json::Value;

pub(super) const STORY: Story = Story::page(
    Section::Patterns,
    "Entity view",
    Icon::FileText,
    "Edit content, review child briefs and open a child for details.",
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
    draft: Option<Draft>,
    expanded_briefs: HashSet<&'static str>,
    collapsed_tables: HashSet<(&'static str, &'static str)>,
}

#[derive(Clone)]
struct Draft {
    field: Field,
    original: Option<Value>,
    value: InputValue,
    empty: bool,
}

impl Draft {
    fn new(field: Field, original: Option<Value>) -> Self {
        Self {
            field,
            value: InputValue::new(field.kind, original.as_ref()),
            empty: field.optional && original.as_ref().is_some_and(Value::is_null),
            original,
        }
    }

    fn result(&self) -> Result<Value, String> {
        if self.empty {
            return Ok(Value::Null);
        }
        self.value.parse(self.field.kind)
    }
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
        .text_size(px(16.))
        .line_height(px(24.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}

fn section(label: &'static str, t: Theme) -> Stateful<Div> {
    column()
        .id(label)
        .role(Role::Group)
        .aria_label(label)
        .border_t_1()
        .border_color(t.border.opacity(0.75))
        .pt(px(18.))
        .gap(px(9.))
}

fn edit(field: Field, value: Option<Value>, t: Theme, cx: &Context<Gallery>) -> Stateful<Div> {
    let action = format!("Edit {} {}", field.group.label(), field.name);
    Button::new("edit", "Edit")
        .aria_label(action)
        .icon(Icon::Pencil)
        .icon_color(t.muted_foreground)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconExtraSmall)
        .on_click(cx.listener(move |g, _, _, cx| {
            g.story.state::<View>(cx).update(cx, |view, _| {
                view.draft = Some(Draft::new(field, value.clone()));
            });
            cx.notify();
        }))
        .render(t)
        .debug_selector(move || format!("edit-{}", field.name))
}

fn brief_toggle(
    path: &'static str,
    expanded: bool,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let icon = if expanded {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    left_sidebar::row("brief", "Brief", false, t)
        .debug_selector(|| "toggle-brief".into())
        .aria_expanded(expanded)
        .text_size(px(13.))
        .text_color(if expanded {
            t.foreground
        } else {
            t.muted_foreground
        })
        .gap(px(4.))
        .ml(px(-6.))
        .child(icon.render(13., t.muted_foreground))
        .child("Brief")
        .on_click(cx.listener(move |g, _, _, cx| {
            g.story.state::<View>(cx).update(cx, |view, _| {
                if !view.expanded_briefs.remove(path) {
                    view.expanded_briefs.insert(path);
                }
            });
            cx.notify();
        }))
}

fn editor(
    name: &'static str,
    draft: Draft,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let field = draft.field;
    let label = field.name;
    let result = draft.result();
    let disabled = result
        .as_ref()
        .map_or(true, |value| draft.original.as_ref() == Some(value));
    let mut body = column()
        .gap(px(12.))
        .child(draft.render_input(t, window, cx));
    if field.optional {
        body = body.child(
            Checkbox::new("mark-empty", "Mark empty", draft.empty)
                .on_click(cx.listener(|g, _, _, cx| {
                    g.story.state::<View>(cx).update(cx, |view, _| {
                        if let Some(draft) = &mut view.draft {
                            draft.empty = !draft.empty;
                        }
                    });
                    cx.notify();
                }))
                .render(t)
                .debug_selector(|| "mark-empty".into()),
        );
    }
    if let Err(message) = &result {
        body = body.child(
            div()
                .debug_selector(|| "field-error".into())
                .text_size(px(13.))
                .text_color(t.destructive)
                .child(message.clone()),
        );
    }
    Dialog::new("entity-dialog", format!("Edit {label}"))
        .description(format!(
            "{name} · {} · {}",
            field.group.label(),
            field.kind.label()
        ))
        .content_gap(16.)
        .body(body)
        .cancel("Cancel")
        .confirm("Save")
        .confirm_disabled(disabled)
        .on_action(cx.listener(move |g, action: &DialogAction, _, cx| {
            g.story
                .state::<View>(cx)
                .update(cx, |view, _| view.draft = None);
            if *action == DialogAction::Confirm
                && !disabled
                && let Ok(value) = &result
            {
                g.story.state::<Inspector>(cx).update(cx, |state, _| {
                    state.save(name, field.group, field.name, value.clone());
                });
                g.story.log(format!("Saved {label} on {name}"));
            }
            cx.notify();
        }))
        .render(t, window, cx)
}

pub(super) fn panel(
    g: &Gallery,
    path: &'static str,
    open: SelectFile,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let name = file_name(path);
    let t = g.theme;
    let view = g.story.state::<View>(cx);
    let draft = view.read(cx).draft.clone();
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
                    left_sidebar::row("parent", format!("Open parent {label}"), false, t)
                        .debug_selector(|| "entity-parent".into())
                        .ml_auto()
                        .mr(px(-6.))
                        .text_color(t.muted_foreground)
                        .text_size(px(12.))
                        .child(Icon::ArrowUp.render(13., t.muted_foreground))
                        .child(div().truncate().child(label))
                        .on_click(cx.listener(move |g, _, _, cx| open(g, parent, cx))),
                )
            });
        let mut doc = column().gap(px(20.));
        if Inspector::kind(name) == "Entity type" {
            doc = doc.child(display::definition(name, t));
        } else {
            doc = doc
                .children(display::group(Group::Content, &fields, t, cx))
                .children(children::tables(path, open, g, cx));
        }
        let doc = column()
            .w_full()
            .max_w(px(840.))
            .pt(px(14.))
            .pb(px(36.))
            .gap(px(14.))
            .child(actions)
            .when(expanded, |s| {
                s.children(
                    display::group(Group::Brief, &fields, t, cx)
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
            .text_size(px(13.))
            .line_height(px(19.))
            .px(relative(0.045))
            .overflow_y_scroll()
            .child(doc)
            .when_some(draft, |s, draft| {
                s.child(editor(name, draft, t, window, cx))
            })
            .into_any_element()
    })
}

#[cfg(all(test, debug_assertions))]
mod tests;
