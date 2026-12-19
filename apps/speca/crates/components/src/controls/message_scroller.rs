use crate::{Button, ButtonSize, ButtonVariant, Icon, ScrollArea, Theme};
use gpui::{
    AnyElement, App, Div, ElementId, ScrollHandle, SharedString, Stateful, Window, div, prelude::*,
    px, relative,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MessageScrollPosition {
    Start,
    End,
}

pub struct MessageScroller {
    id: ElementId,
    label: SharedString,
    handle: ScrollHandle,
    items: Vec<AnyElement>,
    initial: MessageScrollPosition,
    follow: bool,
    jump_start: bool,
    jump_end: bool,
    gap: f32,
    padding_x: f32,
    padding_y: f32,
    max_width: Option<f32>,
    center_single_item: bool,
}

impl ParentElement for MessageScroller {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(elements);
    }
}

impl MessageScroller {
    pub fn new(id: impl Into<ElementId>, handle: &ScrollHandle) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            label: "Messages".into(),
            items: Vec::new(),
            initial: MessageScrollPosition::End,
            follow: false,
            jump_start: true,
            jump_end: true,
            gap: 32.,
            padding_x: 0.,
            padding_y: 0.,
            max_width: None,
            center_single_item: false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn initial(mut self, position: MessageScrollPosition) -> Self {
        self.initial = position;
        self
    }

    pub fn follow(mut self, follow: bool) -> Self {
        self.follow = follow;
        self
    }

    pub fn show_jump_buttons(mut self, show: bool) -> Self {
        self.jump_start = show;
        self.jump_end = show;
        self
    }

    pub fn show_jump_to_start(mut self, show: bool) -> Self {
        self.jump_start = show;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding_x = padding;
        self.padding_y = padding;
        self
    }

    pub fn padding_x(mut self, padding: f32) -> Self {
        self.padding_x = padding;
        self
    }

    pub fn max_content_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    pub fn center_single_item(mut self, center: bool) -> Self {
        self.center_single_item = center;
        self
    }

    pub fn render(self, theme: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let handle = self.handle;
        let first = handle.bounds().size.height == px(0.);
        let edge = px(8.);
        let at_start = handle.offset().y >= -edge;
        let at_end = handle.max_offset().y + handle.offset().y <= edge;
        // Only follow incoming messages while the reader is already at the bottom.
        let follow = if first {
            self.initial == MessageScrollPosition::End
        } else {
            self.follow && at_end
        };
        if follow {
            handle.scroll_to_bottom();
        }

        let jump = |to_end: bool| {
            let handle = handle.clone();
            Button::new(
                if to_end { "end" } else { "start" },
                if to_end {
                    "Scroll to end"
                } else {
                    "Scroll to start"
                },
            )
            .icon(if to_end {
                Icon::ArrowDown
            } else {
                Icon::ArrowUp
            })
            .size(ButtonSize::IconSmall)
            .variant(ButtonVariant::Outline)
            .on_click(move |_, window, _| {
                if to_end {
                    handle.scroll_to_bottom();
                } else {
                    handle.set_offset(Default::default());
                }
                window.refresh();
            })
            .render(theme)
            .debug_selector(move || {
                if to_end {
                    "jump-end".into()
                } else {
                    "jump-start".into()
                }
            })
            .absolute()
            .left(relative(0.5))
            .ml(px(-14.))
            .bg(theme.background)
            .when_else(to_end, |s| s.bottom_4(), |s| s.top_4())
        };
        let count = self.items.len();
        ScrollArea::new(self.id, &handle)
            .auto_hide(true)
            .children(self.items.into_iter().enumerate().map(|(i, item)| {
                div()
                    .min_w_0()
                    .flex_none()
                    .w_full()
                    .when(count == 1 && self.center_single_item, |s| {
                        s.min_h_full().flex().flex_col().justify_center()
                    })
                    .when_some(self.max_width, |s, width| s.mx_auto().max_w(px(width)))
                    .px(px(self.padding_x))
                    .pt(px(if i == 0 { self.padding_y } else { self.gap }))
                    .when(i + 1 == count, |s| s.pb(px(self.padding_y)))
                    .child(item)
            }))
            .render(theme, window, cx)
            .aria_label(self.label)
            .size_full()
            .min_h_0()
            .min_w_0()
            .when(self.jump_start && !at_start, |s| s.child(jump(false)))
            .when(self.jump_end && !at_end, |s| s.child(jump(true)))
    }
}
