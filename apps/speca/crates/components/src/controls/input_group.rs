use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, MouseButton, Role, Stateful, Window, div,
    prelude::*, px,
};

use super::input::{TextInput, field_border};
use crate::{Theme, UiText};

type Customize<T> = Box<dyn FnOnce(T) -> T>;

pub struct InputGroup<const MULTILINE: bool> {
    id: ElementId,
    editor: TextInput<MULTILINE>,
    before: Vec<AnyElement>,
    after: Vec<AnyElement>,
    above: Vec<AnyElement>,
    below: Vec<AnyElement>,
    editor_style: Option<Customize<Stateful<Div>>>,
    block_end_style: Option<Customize<Div>>,
    bordered: bool,
    radius: f32,
    ring_width: f32,
}

impl<const MULTILINE: bool> InputGroup<MULTILINE> {
    pub fn new(id: impl Into<ElementId>, editor: TextInput<MULTILINE>) -> Self {
        Self {
            id: id.into(),
            editor,
            before: vec![],
            after: vec![],
            above: vec![],
            below: vec![],
            editor_style: None,
            block_end_style: None,
            bordered: true,
            radius: Theme::RADIUS_LG,
            ring_width: 3.,
        }
    }

    pub fn inline_start(mut self, element: impl IntoElement) -> Self {
        self.before.push(element.into_any_element());
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub(super) fn ring_width(mut self, width: f32) -> Self {
        self.ring_width = width;
        self
    }

    pub fn inline_end(mut self, element: impl IntoElement) -> Self {
        self.after.push(element.into_any_element());
        self
    }

    pub fn block_start(mut self, element: impl IntoElement) -> Self {
        self.above.push(element.into_any_element());
        self
    }

    pub fn block_end(mut self, element: impl IntoElement) -> Self {
        self.below.push(element.into_any_element());
        self
    }

    pub fn editor_style(
        mut self,
        style: impl FnOnce(Stateful<Div>) -> Stateful<Div> + 'static,
    ) -> Self {
        self.editor_style = Some(Box::new(style));
        self
    }

    pub fn block_end_style(mut self, style: impl FnOnce(Div) -> Div + 'static) -> Self {
        self.block_end_style = Some(Box::new(style));
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let focus = self.editor.focus.clone().unwrap_or_else(|| {
            window
                .use_keyed_state(self.id.clone(), cx, |_, cx| {
                    cx.focus_handle().tab_index(0).tab_stop(true)
                })
                .read(cx)
                .clone()
        });
        let disabled = self.editor.disabled;
        let invalid = self.editor.invalid;
        let focused = !disabled && focus.is_focused(window);
        // The group draws the border around both the editor and its addons.
        let height = px(self.editor.size.height() - 2.);
        let padding = self.editor.size.padding();
        let control = self
            .editor
            .focus_handle(&focus)
            .bordered(false)
            .render(theme, window, cx)
            .h_auto()
            .when(!MULTILINE, |s| s.h(height))
            .pl(px(if self.before.is_empty() { padding } else { 6. }))
            .pr(px(if self.after.is_empty() { padding } else { 6. }))
            .flex_1()
            .min_w_0()
            .when_some(self.editor_style, |s, customize| customize(s));
        let addon = || {
            div()
                .flex()
                .items_center()
                .gap_2()
                .ui_text()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.muted_foreground)
                .when(disabled, |s| s.opacity(0.5))
        };
        let wrapper = div()
            .id(self.id)
            .role(Role::Group)
            .flex()
            .w_full()
            .min_w_0()
            .flex_col()
            .when(self.bordered, |s| s.bg(theme.background))
            .when(!disabled, |s| {
                s.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !window.default_prevented() {
                        window.focus(&focus, cx);
                        window.prevent_default();
                    }
                })
            })
            .when(!self.above.is_empty(), |s| {
                s.child(
                    addon()
                        .px(px(padding))
                        .pt_2()
                        .pb(px(6.))
                        .children(self.above),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .when(!MULTILINE, |s| s.h(height))
                    .when(!self.before.is_empty(), |s| {
                        s.child(addon().pl_2().children(self.before))
                    })
                    .child(control)
                    .when(!self.after.is_empty(), |s| {
                        s.child(addon().pr_2().children(self.after))
                    }),
            )
            .when(!self.below.is_empty(), |s| {
                s.child(
                    addon()
                        .px(px(padding))
                        .pt(px(6.))
                        .pb_2()
                        .when_some(self.block_end_style, |s, customize| customize(s))
                        .children(self.below),
                )
            });
        if !self.bordered {
            return wrapper;
        }
        field_border(
            wrapper,
            theme,
            invalid,
            focused,
            self.radius,
            self.ring_width,
        )
        .when(invalid, |s| s.border_color(theme.destructive))
    }
}
