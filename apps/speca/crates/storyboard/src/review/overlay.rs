use super::Review;
use crate::Gallery;
use components::{Icon, Theme};
use gpui::{
    Bounds, Context, CursorStyle, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Window, canvas, div, fill, point, prelude::*, px, size,
};

type Rect = Bounds<Pixels>;

impl Review {
    pub(crate) fn overlay(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        let overlay = div()
            .absolute()
            .inset_0()
            .size_full()
            .occlude()
            .overflow_hidden();
        let images = match &self.images {
            None if !self.rendering => return overlay,
            None => return overlay.bg(t.background.opacity(0.45)),
            Some(Err(error)) => {
                return overlay
                    .bg(t.background)
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_5()
                    .child(
                        div()
                            .max_w(px(560.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(Icon::Warning.render(22., t.destructive))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .child(error.chars().take(360).collect::<String>()),
                            ),
                    );
            }
            Some(Ok(images)) => images,
        };
        let images = images.clone();
        let split = match self.view {
            _ if images.before.is_none() => 0.,
            0 => 1.,
            2 => 0.,
            _ => self.split,
        };
        let draggable = self.view == 1 && images.before.is_some();
        let paint = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                // Clip both images at the same x without reflowing either layout.
                let x = bounds.left() + bounds.size.width * split;
                let before = Rect::from_corners(bounds.origin, point(x, bounds.bottom()));
                let after = Rect::from_corners(point(x, bounds.top()), bounds.bottom_right());
                if let Some(image) = images.before {
                    let _ = window.paint_image(before, bounds, Default::default(), image, 0, false);
                }
                let _ =
                    window.paint_image(after, bounds, Default::default(), images.after, 0, false);
                if split > 0. && split < 1. {
                    paint_divider(window, t, bounds, x);
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();
        overlay.bg(t.background).child(paint).when(draggable, |s| {
            s.cursor(CursorStyle::ResizeLeftRight)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|g, event: &MouseDownEvent, _, cx| {
                        if let Some(review) = &mut g.review {
                            review.dragging = true;
                            g.move_divider(event.position.x, cx);
                        }
                    }),
                )
                .on_mouse_move(cx.listener(|g, event: &MouseMoveEvent, _, cx| {
                    if event.pressed_button == Some(MouseButton::Left) {
                        g.move_divider(event.position.x, cx);
                    }
                }))
                .on_mouse_up(MouseButton::Left, cx.listener(Gallery::finish_drag))
                .on_mouse_up_out(MouseButton::Left, cx.listener(Gallery::finish_drag))
        })
    }
}

impl Gallery {
    fn move_divider(&mut self, x: Pixels, cx: &mut Context<Self>) {
        if let Some(review) = &mut self.review
            && review.dragging
        {
            let bounds = self.stage_bounds.get();
            review.split = ((x - bounds.left()) / bounds.size.width).clamp(0.01, 0.99);
            cx.notify();
        }
    }

    fn finish_drag(&mut self, event: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.move_divider(event.position.x, cx);
        if let Some(review) = &mut self.review {
            review.dragging = false;
        }
    }
}

fn paint_divider(window: &mut Window, t: Theme, stage: Rect, x: Pixels) {
    let line = Rect::centered_at(point(x, stage.center().y), size(px(1.), stage.size.height));
    window.paint_quad(fill(line.dilate(px(1.)), t.background.opacity(0.8)));
    window.paint_quad(fill(line, t.primary));
    // Keep the handle clear of the centered component.
    let center = point(x, (stage.top() + px(32.)).min(stage.center().y));
    let grip = Rect::centered_at(center, size(px(18.), px(34.)));
    window.paint_quad(fill(grip, t.primary).corner_radii(px(9.)));
    for dx in [-2., 2.] {
        let mark = Rect::centered_at(center + point(px(dx), px(0.)), size(px(1.), px(12.)));
        window.paint_quad(fill(mark, t.primary_foreground));
    }
}
