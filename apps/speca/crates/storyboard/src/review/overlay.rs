use crate::{Catalog, Gallery, Theme};
use gpui::{
    Bounds, Context, CursorStyle, DispatchPhase, Div, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Role, Window, canvas, div, fill, point, prelude::*, px,
    relative, size,
};

type Rect = Bounds<Pixels>;

pub(super) fn split<C: Catalog>(
    before: impl IntoElement,
    after: impl IntoElement,
    fraction: f32,
    t: Theme,
    cx: &Context<Gallery<C>>,
) -> Div {
    let drag = cx.listener(|g, event: &MouseMoveEvent, _, cx| {
        g.move_divider(event.position.x, cx);
    });
    let divider = div()
        .id("comparison-divider")
        .debug_selector(|| "comparison-divider".into())
        .role(Role::Splitter)
        .tab_index(0)
        .aria_label("Comparison divider")
        .aria_numeric_value((fraction * 100.).into())
        .aria_min_numeric_value(1.)
        .aria_max_numeric_value(99.)
        .absolute()
        .left(relative(fraction))
        .ml(px(-9.))
        .w(px(18.))
        .h_full()
        .occlude()
        .cursor(CursorStyle::ResizeLeftRight)
        .focus_visible(|s| s.bg(t.ring.opacity(0.25)))
        .on_key_down(cx.listener(|g, event: &KeyDownEvent, _, cx| {
            if let Some(review) = g.review.as_mut() {
                let next = match event.keystroke.key.as_str() {
                    "left" => review.split - 0.05,
                    "right" => review.split + 0.05,
                    "home" => 0.01,
                    "end" => 0.99,
                    _ => return,
                };
                review.split = next.clamp(0.01, 0.99);
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|g, event: &MouseDownEvent, _, cx| {
                if let Some(review) = g.review.as_mut() {
                    review.dragging = true;
                    g.move_divider(event.position.x, cx);
                }
            }),
        )
        .on_mouse_up(MouseButton::Left, cx.listener(Gallery::finish_drag))
        .on_mouse_up_out(MouseButton::Left, cx.listener(Gallery::finish_drag))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_divider(window, t, bounds);
                    // A fast drag can leave the divider between frames.
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture
                            && event.pressed_button == Some(MouseButton::Left)
                        {
                            drag(event, window, cx);
                        }
                    });
                },
            )
            .size_full(),
        );
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .child(panel(before, fraction, true))
        .child(panel(after, 1. - fraction, false))
        .child(divider)
}

// The outer box clips paint and hit tests. Give the inner box the full stage
// width and pin both boxes to the same edge so dragging never reflows a story.
fn panel(stage: impl IntoElement, fraction: f32, left: bool) -> Div {
    let anchored = |width| {
        div()
            .absolute()
            .top_0()
            .h_full()
            .w(relative(width))
            .when_else(left, |s| s.left_0(), |s| s.right_0())
    };
    anchored(fraction)
        .overflow_hidden()
        .child(anchored(fraction.recip()).flex().flex_col().child(stage))
}

impl<C: Catalog> Gallery<C> {
    fn move_divider(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let bounds = self.stage_bounds();
        if let Some(review) = self.review.as_mut()
            && review.dragging
        {
            review.split = ((x - bounds.left()) / bounds.size.width).clamp(0.01, 0.99);
            cx.notify();
        }
    }

    fn finish_drag(&mut self, event: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.move_divider(event.position.x, cx);
        if let Some(review) = self.review.as_mut() {
            review.dragging = false;
        }
    }
}

fn paint_divider(window: &mut Window, t: Theme, bounds: Rect) {
    let line = Rect::centered_at(bounds.center(), size(px(1.), bounds.size.height));
    window.paint_quad(fill(line.dilate(px(1.)), t.background.opacity(0.8)));
    window.paint_quad(fill(line, t.primary));
    // Keep the handle clear of the centered component.
    let center = point(
        bounds.center().x,
        (bounds.top() + px(32.)).min(bounds.center().y),
    );
    let grip = Rect::centered_at(center, size(px(18.), px(34.)));
    window.paint_quad(fill(grip, t.primary).corner_radii(px(9.)));
    for dx in [-2., 2.] {
        let mark = Rect::centered_at(center + point(px(dx), px(0.)), size(px(1.), px(12.)));
        window.paint_quad(fill(mark, t.primary_foreground));
    }
}
