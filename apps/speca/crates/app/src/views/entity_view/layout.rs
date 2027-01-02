use super::{column, comments, document, page_content, refresh};
use components::{Button, ButtonSize, ButtonVariant, Collapsible, Icon, Theme, UiText};
use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, ScrollHandle, SharedString, Stateful, Window, div,
    prelude::*, px,
};
use std::rc::Rc;

/// A standalone section uses the same margins and reading width as a full entity.
pub fn page(id: impl Into<ElementId>, content: impl IntoElement, t: Theme) -> Stateful<Div> {
    document(id, t, None).child(page_content(0.).child(content))
}

/// The document owns the reading column and the spacing between its immediate children.
pub struct EntityView {
    pub header: AnyElement,
    pub brief: Option<AnyElement>,
    pub content: Option<AnyElement>,
    pub children: Vec<AnyElement>,
}

impl EntityView {
    pub fn render(
        self,
        path: &'static str,
        label: impl Into<SharedString>,
        bottom_inset: f32,
        scroll: Option<&ScrollHandle>,
        t: Theme,
    ) -> Stateful<Div> {
        let body = column()
            .gap(px(20.))
            .children(self.content)
            .children(self.children);
        let doc = page_content(bottom_inset)
            .child(self.header)
            .when_some(self.brief, |s, brief| s.child(brief_section(brief, t)))
            .child(body);
        document(("entity".into(), path), t, scroll)
            .debug_selector(move || format!("entity-{path}"))
            .aria_label(label)
            .child(doc)
    }
}

fn brief_section(fields: impl IntoElement, t: Theme) -> Div {
    column()
        .pb(px(14.))
        .border_b_1()
        .border_color(t.border)
        .debug_selector(|| "entity-brief".into())
        .child(fields)
}

pub(super) enum HeaderAction {
    ShowBrief(bool),
    Save,
    OpenParent,
}

type Action = Rc<dyn Fn(&HeaderAction, &mut Window, &mut App)>;

#[derive(Default)]
pub struct EntityHeader {
    pub external_source: Option<&'static str>,
    pub brief_expanded: Option<bool>,
    pub parent: Option<SharedString>,
    pub save_enabled: Option<bool>,
}

impl EntityHeader {
    pub fn render(
        self,
        label: &'static str,
        comment_count: Option<usize>,
        phase: Option<refresh::ReviewPhase>,
        t: Theme,
    ) -> Div {
        self.render_with(
            label.into(),
            comment_count.map(|count| comments::trigger(label, count, t)),
            phase.map(|phase| refresh::refresh_button(phase, t)),
            None,
            t,
        )
    }

    pub(super) fn render_with(
        self,
        label: SharedString,
        comments: Option<Div>,
        refresh: Option<Stateful<Div>>,
        action: Option<Action>,
        t: Theme,
    ) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .debug_selector(|| "entity-header".into())
            .when_some(self.external_source, |s, source| {
                s.h(px(26.))
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .debug_selector(|| "external-source".into())
                    .child(Icon::Lock.render(14., t.muted_foreground))
                    .child("Read-only")
                    .child("·")
                    .child(source)
            })
            .when_some(self.brief_expanded, |s, expanded| {
                let mut brief = Collapsible::new("brief", "Brief", expanded);
                if let Some(action) = action.clone() {
                    brief = brief.on_change(move |open, window, cx| {
                        action(&HeaderAction::ShowBrief(*open), window, cx)
                    });
                }
                s.child(
                    brief
                        .render_compact_trigger(t)
                        .debug_selector(|| "toggle-brief".into())
                        .text_size(px(13.))
                        .text_color(if expanded {
                            t.foreground
                        } else {
                            t.muted_foreground
                        })
                        .gap(px(4.))
                        .ml(px(-6.)),
                )
            })
            .children(comments)
            .children(refresh)
            .when_some(self.save_enabled, |s, enabled| {
                let mut save = Button::new("save-file", "Save")
                    .aria_label(format!("Save {label}"))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::ExtraSmall)
                    .disabled(!enabled);
                if let Some(action) = action.clone() {
                    save =
                        save.on_click(move |_, window, cx| action(&HeaderAction::Save, window, cx));
                }
                s.child(save.render(t).debug_selector(|| "save-file".into()))
            })
            .when_some(self.parent, |s, parent| {
                let mut button = Button::new("parent", parent.clone())
                    .aria_label(format!("Open parent {parent}"))
                    .icon(Icon::ArrowUp)
                    .icon_color(t.muted_foreground)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::ExtraSmall);
                if let Some(action) = action {
                    button = button.on_click(move |_, window, cx| {
                        action(&HeaderAction::OpenParent, window, cx)
                    });
                }
                s.child(
                    button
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
            })
    }
}
