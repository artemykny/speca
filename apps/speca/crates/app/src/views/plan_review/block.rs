use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{
    AnyElement, AvailableSpace, Bounds, Div, Pixels, ScrollHandle, Stateful, Window, canvas, div,
    prelude::*, px,
};

#[derive(Default)]
struct Layout {
    width: Pixels,
    // Row boundaries, including the bottom of the last row. Wrapped rows vary in height.
    offsets: Vec<Pixels>,
}

/// Keep the full scroll height while building just the visible rows of a static block.
#[derive(Default)]
pub(super) struct Rows(Rc<RefCell<Layout>>);

impl Rows {
    pub fn render(
        &self,
        count: usize,
        rows: impl FnOnce(Range<usize>) -> Div + 'static,
    ) -> AnyElement {
        let measured = self.0.clone();
        let layout = self.0.borrow();
        if layout.offsets.len() != count + 1 {
            return rows(0..count)
                .on_children_prepainted(move |children, _, _| {
                    let Some(first) = children.first() else {
                        return;
                    };
                    let mut layout = measured.borrow_mut();
                    layout.width = first.size.width;
                    layout.offsets.clear();
                    layout.offsets.push(px(0.));
                    layout
                        .offsets
                        .extend(children.iter().map(|child| child.bottom() - first.top()));
                })
                .into_any_element();
        }

        let height = layout.offsets[count];
        deferred(move |bounds, window| {
            // The clip already reflects jumps and folds made in this frame.
            let clip = window.content_mask().bounds.intersect(bounds);
            let mut layout = measured.borrow_mut();
            let visible = (!clip.is_empty()).then(|| {
                let top = clip.top() - bounds.top();
                let bottom = clip.bottom() - bounds.top();
                let start = layout.offsets[1..].partition_point(|y| *y <= top);
                let end = layout.offsets[..count].partition_point(|y| *y < bottom);
                rows(start..end)
                    .h(height)
                    .pt(layout.offsets[start])
                    .into_any_element()
            });
            if bounds.size.width != layout.width {
                layout.offsets.clear();
                window.request_animation_frame();
            }
            visible
        })
        .h(height)
        .into_any_element()
    }
}

// The header covers the same area as the diff, but only its button moves and receives clicks.
pub(super) fn header(
    height: Pixels,
    scroll: &ScrollHandle,
    render: impl FnOnce(bool) -> Div + 'static,
) -> impl IntoElement {
    let scroll = scroll.clone();
    deferred(move |bounds, window| {
        let viewport = scroll.bounds();
        let top = bounds.top();
        if bounds.size.height > viewport.size.height {
            bounds.origin.y = viewport.top().min(bounds.bottom() - height).max(top);
        }
        bounds.size.height = height;
        visible(bounds, window).then(|| render(bounds.top() > top).size_full().into_any_element())
    })
    .absolute()
    .inset_0()
}

pub(super) fn control(height: f32, render: impl FnOnce() -> Stateful<Div> + 'static) -> Div {
    div().flex_none().child(
        deferred(move |bounds, window| {
            visible(bounds, window).then(|| render().size_full().into_any_element())
        })
        .h(px(height)),
    )
}

// Retain the whole tab order for keyboard and assistive navigation.
fn visible(bounds: &Bounds<Pixels>, window: &Window) -> bool {
    bounds.intersects(&window.content_mask().bounds)
        || window.last_input_was_keyboard()
        || window.is_a11y_active()
}

fn deferred(
    render: impl FnOnce(&mut Bounds<Pixels>, &mut Window) -> Option<AnyElement> + 'static,
) -> impl IntoElement + Styled {
    canvas(
        move |mut bounds, window, cx| {
            let mut element = render(&mut bounds, window)?;
            element.prepaint_as_root(
                bounds.origin,
                bounds.size.map(AvailableSpace::Definite),
                window,
                cx,
            );
            Some(element)
        },
        |_, element, window, cx| {
            if let Some(mut element) = element {
                element.paint(window, cx);
            }
        },
    )
    .w_full()
    .flex_none()
}
