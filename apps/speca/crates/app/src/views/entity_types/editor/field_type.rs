mod menu;

use super::{Container, Cx, Editor, Kind, Name, WorkspaceScreen, column, modify, row};
use crate::views::entity_types::kind_icon;
use components::{
    Button, ButtonVariant, Icon, Label, OverlayAlign, OverlaySide, Placement, Popover,
    PopoverHandle, Theme, UiText,
};
use gpui::{Div, Hsla, Pixels, Window, div, prelude::*, px, relative};

pub(super) fn type_indent(depth: usize) -> Pixels {
    px(16. * depth.min(5) as f32)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    Value(Kind),
    Container(Container),
}

impl Choice {
    fn label(self) -> String {
        match self {
            Self::Value(Kind::Entity(name)) => name.into(),
            Self::Value(kind) => kind.label(),
            Self::Container(Container::Array) => "Array".into(),
            Self::Container(Container::Map) => "Map".into(),
        }
    }

    fn icon(self, t: Theme) -> (Icon, Hsla) {
        let icon = match self {
            Self::Value(Kind::Entity(_)) => return (Icon::Type, t.chart[2]),
            Self::Value(kind) => kind_icon(kind),
            Self::Container(Container::Array) => Icon::Rows,
            Self::Container(Container::Map) => Icon::Table,
        };
        (icon, t.muted_foreground)
    }
}

impl Editor {
    fn type_at(&self, depth: usize) -> Option<Choice> {
        if let Some(&container) = self.containers.get(depth) {
            return Some(Choice::Container(container));
        }
        self.value.map(|kind| {
            Choice::Value(match kind {
                Kind::Choice(_) => Kind::Choice(&[]),
                other => other,
            })
        })
    }

    fn choose_type(&mut self, depth: usize, choice: Choice) {
        match choice {
            Choice::Container(kind) => {
                // Switching collections keeps the existing value type.
                if let Some(layer) = self.containers.get_mut(depth) {
                    *layer = kind;
                } else {
                    self.containers.push(kind);
                }
            }
            Choice::Value(kind) => {
                self.containers.truncate(depth);
                self.value = Some(kind);
            }
        }
    }

    pub(super) fn type_pickers(
        &self,
        g: &WorkspaceScreen,
        window: &mut Window,
        cx: &mut Cx,
    ) -> Div {
        let root = if self.group.is_some() {
            "Field type"
        } else {
            "Entity type"
        };
        let labels = std::iter::once(root).chain(self.containers.iter().map(|kind| match kind {
            Container::Map => "Map values",
            Container::Array => "Array items",
        }));
        column()
            .gap_2()
            .children(labels.enumerate().map(|(depth, title)| {
                let t = g.theme;
                let picker = TypePicker {
                    depth,
                    current: self.type_at(depth),
                    entities_only: self.group.is_none(),
                    handle: PopoverHandle::new(("type-picker", depth), window, cx),
                };
                let label = Label::new(title)
                    .render(t)
                    .debug_selector(move || format!("field-type-label-{depth}"))
                    .flex_1()
                    .min_w_0()
                    .ml(type_indent(depth))
                    .when(depth > 0, |s| {
                        s.relative().child(
                            div()
                                .absolute()
                                .left(px(-12.))
                                .bottom(relative(0.5))
                                .w(px(8.))
                                .h(px(20.))
                                .border_l_1()
                                .border_b_1()
                                .rounded_bl_sm()
                                .border_color(t.border),
                        )
                    });
                row()
                    .child(label)
                    .child(picker.render(title, g, window, cx))
            }))
    }
}

#[derive(Clone)]
struct TypePicker {
    depth: usize,
    current: Option<Choice>,
    entities_only: bool,
    handle: PopoverHandle,
}

impl TypePicker {
    fn render(
        self,
        title: Name,
        g: &WorkspaceScreen,
        window: &mut Window,
        cx: &mut Cx,
    ) -> impl IntoElement {
        let t = g.theme;
        let depth = self.depth;
        let entities_only = self.entities_only;
        let owner = match self.current {
            Some(Choice::Value(Kind::Entity(name))) => {
                g.sidebar.catalog.library.owner(name).map(|p| p.name)
            }
            _ => None,
        };
        let value = self
            .current
            .map_or_else(|| "Choose type".to_string(), Choice::label);
        let text = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .when(self.current.is_none(), |s| s.text_color(t.muted_foreground))
            .child(value.clone());
        let content = row()
            .flex_1()
            .gap(px(6.))
            .when_some(self.current, |s, choice| {
                let (icon, color) = choice.icon(t);
                s.child(icon.render(15., color))
            })
            .child(text)
            .when_some(owner, |s, name| {
                s.child(
                    div()
                        .max_w(relative(0.38))
                        .truncate()
                        .compact_meta_text()
                        .text_color(t.muted_foreground)
                        .child(name),
                )
            });
        let trigger = Button::icon_action("choose-type", format!("{title}, {value}"), content)
            .variant(ButtonVariant::Outline)
            .popup_trigger()
            .render(t)
            .w_full()
            .min_w_0()
            .px_2()
            .when_some(owner, |s, name| s.aria_description(name))
            .child(Icon::ChevronDown.render(15., t.muted_foreground))
            .debug_selector(move || {
                if entities_only {
                    "reference-type".into()
                } else {
                    format!("field-type-{depth}")
                }
            });
        let target = self.handle.trigger_bounds(cx);
        let below = window.viewport_size().height - target.bottom();
        // Keep the search box stationary as packages expand and results shrink.
        // Prefer opening down if the built-in choices fit below the trigger.
        let above = below < px(260.) && target.top() > below;
        let side = if above {
            OverlaySide::Top
        } else {
            OverlaySide::Bottom
        };
        let space = if above { target.top() } else { below };
        let height = (space - px(12.)).clamp(px(0.), px(360.));
        let menu = if self.handle.is_open(cx) {
            self.menu(g, owner, window, cx)
                .max_h(height)
                .when(above, |s| s.h(height))
        } else {
            div()
        };
        Popover::new(("type-picker", depth), trigger, menu)
            .handle(self.handle)
            .compact(px(296.), title)
            .placement(Placement {
                align: OverlayAlign::End,
                ..Placement::new(side)
            })
            .render(t, window, cx)
            .w(relative(0.56))
            .min_w(px(144.))
    }

    fn choose(&self, choice: Choice, g: &mut WorkspaceScreen, window: &mut Window, cx: &mut Cx) {
        self.handle.dismiss(window, cx);
        modify(g, cx, |e| e.choose_type(self.depth, choice));
    }
}
