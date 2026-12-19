mod sample;

use super::{
    left_sidebar::{self, ENTRIES, SelectFile, file_name},
    right_sidebar::Inspector,
};
use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{
    Button, ButtonSize, ButtonVariant, Dialog, DialogAction, Icon, OverlayAlign, OverlaySide,
    Placement, Popover, Textarea, Theme,
};
use gpui::{
    AnyElement, Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, relative,
};

pub(super) const STORY: Story = Story::page(
    Section::Patterns,
    "Entity view",
    Icon::FileText,
    "Edit brief and content fields, browse children and leave comments for the next refresh.",
    render,
)
.cases(&["Screen", "Feature", "Folder", "Entity type"]);

#[derive(Default)]
struct View {
    path: Option<&'static str>,
    draft: Option<Draft>,
}

#[derive(Clone)]
struct Draft {
    field: Option<&'static str>,
    original: String,
    text: String,
}

fn render(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let path = g.story.state::<View>(cx).read(cx).path.unwrap_or(
        [
            "Design/Payment form",
            "Product/Checkout",
            "Design/",
            "Entity types/Screen",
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
    let item = path.trim_end_matches('/');
    Some(item.rfind('/').map_or("brief.md", |i| &item[..=i]))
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

fn freshness(
    reason: Option<String>,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let (label, icon, tint) = if reason.is_some() {
        ("Outdated", Icon::Warning, t.chart[4])
    } else {
        ("Fresh", Icon::CheckCircle, t.chart[2])
    };
    let trigger = left_sidebar::row("freshness", label, false, t)
        .debug_selector(move || format!("entity-{label}"))
        .text_size(px(12.))
        .text_color(t.muted_foreground)
        .gap(px(5.))
        .child(icon.render(14., tint))
        .child(label)
        .child(Icon::ChevronDown.render(12., t.muted_foreground));
    let detail = div()
        .p_3()
        .text_size(px(13.))
        .line_height(px(19.))
        .child(reason.unwrap_or_else(|| "The brief and dependencies are up to date.".into()));
    Popover::new("entity-freshness", trigger, detail)
        .placement(Placement {
            align: OverlayAlign::End,
            ..Placement::new(OverlaySide::Bottom)
        })
        .compact(px(234.), "Entity freshness")
        .render(t, window, cx)
}

fn edit(
    field: Option<&'static str>,
    value: &str,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let (label, icon, action) = match field {
        Some(name) => ("Edit", Icon::Pencil, format!("Edit {name}")),
        None => ("Add comment", Icon::Plus, "Add comment".into()),
    };
    let value = value.to_owned();
    Button::new(action.clone(), label)
        .aria_label(action)
        .icon(icon)
        .icon_color(t.muted_foreground)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(move |g, _, _, cx| {
            g.story.state::<View>(cx).update(cx, |view, _| {
                view.draft = Some(Draft {
                    field,
                    original: value.clone(),
                    text: value.clone(),
                });
            });
            cx.notify();
        }))
        .render(t)
        .text_color(t.muted_foreground)
        .debug_selector(move || {
            field.map_or_else(|| "add-comment".into(), |name| format!("edit-{name}"))
        })
}

fn field(
    label: &'static str,
    name: &'static str,
    text: &str,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let title = div()
        .flex()
        .items_center()
        .gap(px(9.))
        .child(heading(label))
        .child(
            div()
                .text_size(px(13.))
                .text_color(t.muted_foreground)
                .child(name),
        )
        .child(edit(Some(name), text, t, cx).ml_auto());
    section(label, t).child(title).child(
        div()
            .debug_selector(move || format!("field-{name}"))
            .text_size(px(14.))
            .line_height(px(22.))
            .text_color(t.foreground.blend(t.muted_foreground.opacity(0.18)))
            .when_else(
                text.is_empty(),
                |s| s.text_color(t.muted_foreground).child("Empty"),
                |s| s.child(text.to_owned()),
            ),
    )
}

fn children(
    path: &'static str,
    open: SelectFile,
    t: Theme,
    cx: &Context<Gallery>,
) -> Stateful<Div> {
    let mut items = ENTRIES
        .iter()
        .copied()
        .filter(|entry| parent(entry) == Some(path))
        .peekable();
    let section = section("Children", t).child(heading("Children"));
    if items.peek().is_none() {
        return section.child(div().text_color(t.muted_foreground).child("No children"));
    }
    section.child(column().children(items.map(|child| {
        let name = file_name(child);
        let (icon, tint) = left_sidebar::file_icon(child, t);
        left_sidebar::row(child, name, false, t)
            .debug_selector(move || format!("child-{child}"))
            .h(px(32.))
            .gap(px(8.))
            .child(icon.render(16., tint))
            .child(left_sidebar::title(name))
            .child(left_sidebar::meta(Inspector::kind(name), t))
            .child(Icon::ChevronRight.render(13., t.muted_foreground))
            .on_click(cx.listener(move |g, _, _, cx| open(g, child, cx)))
    })))
}

fn comments(items: &[String], t: Theme, cx: &Context<Gallery>) -> Stateful<Div> {
    section("Comments", t)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(heading("Comments"))
                .child(edit(None, "", t, cx)),
        )
        .when(items.is_empty(), |s| {
            s.child(
                div()
                    .text_color(t.muted_foreground)
                    .child("No active comments"),
            )
        })
        .children(items.iter().enumerate().map(|(i, comment)| {
            div()
                .debug_selector(move || format!("comment-{i}"))
                .flex()
                .gap(px(8.))
                .child(Icon::ChatCircle.render(15., t.muted_foreground).mt(px(3.)))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_size(px(14.))
                        .line_height(px(21.))
                        .child(comment.clone()),
                )
        }))
}

fn editor(
    name: &'static str,
    draft: Draft,
    t: Theme,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let (title, confirm, disabled) = match draft.field {
        Some(field) => (
            format!("Edit {field}"),
            "Save",
            draft.text == draft.original,
        ),
        None => (
            "Add comment".into(),
            "Save comment",
            draft.text.trim().is_empty(),
        ),
    };
    let field = draft.field;
    let input = Textarea::new("entity-text", draft.text)
        .placeholder(if field.is_some() {
            "Enter a value"
        } else {
            "What should change on the next refresh?"
        })
        .on_change(cx.listener(|g, text: &String, _, cx| {
            g.story.state::<View>(cx).update(cx, |view, _| {
                if let Some(draft) = &mut view.draft {
                    draft.text.clone_from(text);
                }
            });
            cx.notify();
        }))
        .render(t, window, cx)
        .h(px(if matches!(field, Some("Body" | "Summary")) {
            208.
        } else {
            100.
        }))
        .aria_label(field.unwrap_or("Comment"))
        .debug_selector(|| "entity-editor".into());
    Dialog::new("entity-dialog", title)
        .description(name)
        .content_gap(16.)
        .body(input)
        .cancel("Cancel")
        .confirm(confirm)
        .confirm_disabled(disabled)
        .on_action(cx.listener(move |g, action: &DialogAction, _, cx| {
            let draft = g
                .story
                .state::<View>(cx)
                .update(cx, |view, _| view.draft.take());
            if *action == DialogAction::Confirm
                && let Some(draft) = draft
            {
                g.story.state::<Inspector>(cx).update(cx, |state, _| {
                    if let Some(field) = draft.field {
                        state.save(name, field, draft.text);
                    } else {
                        state.comment(name, draft.text.trim().into());
                    }
                });
                g.story
                    .log(format!("Saved {} on {name}", field.unwrap_or("comment")));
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
    let draft = g.story.state::<View>(cx).read(cx).draft.clone();
    let data = g.story.state::<Inspector>(cx);
    let (kind, reason) = data.read(cx).summary(name);
    let id = ("entity".into(), path);
    window.with_element_namespace(id.clone(), |window| {
        let mut trail = div().flex().items_center().justify_between().gap(px(6.));
        if let Some(parent) = parent(path) {
            let label = if parent == "brief.md" {
                "Workspace"
            } else {
                file_name(parent)
            };
            trail = trail.child(
                left_sidebar::row("parent", label, false, t)
                    .debug_selector(|| "entity-parent".into())
                    .aria_label(format!("Open {label}"))
                    .ml(px(-6.))
                    .text_color(t.muted_foreground)
                    .text_size(px(12.))
                    .child(Icon::Folder.render(15., t.muted_foreground))
                    .child(div().truncate().child(label))
                    .on_click(cx.listener(move |g, _, _, cx| open(g, parent, cx))),
            );
        }
        let status = freshness(reason, t, window, cx);
        let mut doc = column()
            .w_full()
            .max_w(px(620.))
            .pt(px(22.))
            .pb(px(36.))
            .gap(px(20.))
            .child(
                column()
                    .gap(px(6.))
                    .child(trail.child(status.ml_auto()))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(26.))
                            .line_height(px(32.))
                            .child(name),
                    ),
            );
        let model = data.read(cx);
        if kind == "Entity type" {
            let (field, child) = sample::schema(name);
            for (section_name, value) in [
                ("Package", "Workspace"),
                ("Brief fields", "Intent"),
                ("Content fields", field),
                ("Child types", child),
            ] {
                doc = doc.child(
                    section(section_name, t)
                        .child(heading(section_name))
                        .child(value),
                );
            }
        } else {
            let (intent, content) = sample::fields(name);
            doc = doc.child(field(
                "Brief",
                "Intent",
                model.text(name, "Intent", intent),
                t,
                cx,
            ));
            if let Some(text) = content {
                let (label, _) = sample::schema(kind);
                doc = doc.child(field(
                    "Content",
                    label,
                    model.text(name, label, text),
                    t,
                    cx,
                ));
            }
            doc =
                doc.child(children(path, open, t, cx))
                    .child(comments(model.comments(name), t, cx));
        }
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
            .px(relative(0.07))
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
