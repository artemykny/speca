use super::{Gallery, action, row};
use components::{Icon, Input, OverlayAlign, OverlaySide, Placement, Popover, Slider, SliderValue};
use gpui::{
    Along, Axis, Context, Div, FontWeight, Pixels, Size, Stateful, Window, div, prelude::*, px,
};

fn dimension(value: Pixels) -> String {
    format!("{:.0}", f32::from(value))
}

impl Gallery {
    pub(super) fn size_menu(
        &self,
        compact: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let custom = self.preview_size != Size::default();
        let trigger = action("size-menu", "Preview size", t)
            .debug_selector(|| "preview-size".into())
            .gap(px(6.))
            .h(px(30.))
            .px_2()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .when(custom, |s| s.bg(t.accent))
            .child(if custom && !compact {
                let size = self
                    .preview_size
                    .map(|v| v.map_or_else(|| "Auto".to_owned(), dimension));
                format!("{} × {}", size.width, size.height)
            } else {
                "Size".to_owned()
            })
            .child(Icon::ChevronDown.render(12., t.muted_foreground));
        let reset = action("auto-size", "Reset preview size", t)
            .debug_selector(|| "reset-size".into())
            .h(px(28.))
            .px_2()
            .gap(px(5.))
            .text_size(px(13.))
            .child(Icon::Reset.render(14., t.muted_foreground))
            .child("Reset")
            .on_click(cx.listener(|g, _, _, cx| {
                g.preview_size = Size::default();
                cx.notify();
            }));
        let fields = div()
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Preview size"),
                    )
                    .child(reset),
            )
            .child(self.size_field(Axis::Horizontal, window, cx))
            .child(self.size_field(Axis::Vertical, window, cx));
        Popover::new("preview-size-menu", trigger, fields)
            .compact(px(278.), "Preview size")
            .placement(Placement {
                align: if self.review.is_some() {
                    OverlayAlign::Start
                } else {
                    OverlayAlign::End
                },
                ..Placement::new(OverlaySide::Bottom)
            })
            .render(t, window, cx)
            .flex_none()
    }

    fn size_field(&self, axis: Axis, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let (id, label) = match axis {
            Axis::Horizontal => ("preview-width", "Width"),
            Axis::Vertical => ("preview-height", "Height"),
        };
        let value = self.preview_size.along(axis);
        let available = self.preview_scroll.bounds().size.along(axis).round();
        let input = Input::new(id, value.map(dimension).unwrap_or_default())
            .placeholder(format!("Auto ({})", dimension(available)))
            .on_change(cx.listener(move |g, text: &String, _, cx| {
                let next = text
                    .trim()
                    .parse::<std::num::NonZeroU16>()
                    .ok()
                    .map(|n| px(n.get().into()));
                if text.is_empty() || next.is_some() {
                    g.preview_size = g.preview_size.apply_along(axis, |_| next);
                }
                cx.notify();
            }))
            .render(t, window, cx)
            .aria_label(format!("{label} in pixels"))
            .debug_selector(move || id.into())
            .h(px(30.))
            .w(px(108.));
        let slider = Slider::new((id, 0usize), value.unwrap_or(available).into())
            .limits(1., f32::from(available).max(2.))
            .on_change(cx.listener(move |g, next: &SliderValue, _, cx| {
                g.preview_size = g.preview_size.apply_along(axis, |_| Some(px(next.start)));
                cx.notify();
            }))
            .render(t, window, cx)
            .aria_label(label)
            .debug_selector(move || format!("{id}-slider"));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                row()
                    .gap_2()
                    .child(div().flex_1().child(label))
                    .child(input)
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(t.muted_foreground)
                            .child("px"),
                    ),
            )
            .child(slider)
    }
}
