use crate::{Story, previews::Host};
use components::{Icon, Label, Slider, SliderValue, UiText};
use gpui::{div, prelude::*, px};
use storyboard::{Host as _, component};

pub(super) const STORY: Story = component!(
    "Slider",
    Icon::Toggle,
    "Adjust the preview scale in ten percent steps.",
    { disabled: false, vertical: false, range: false },
    |host, window, cx| {
        let value = host
            .state::<Option<SliderValue>>(cx)
            .read(cx)
            .unwrap_or(SliderValue {
                start: 100.,
                end: None,
            });
        let end = value.end.unwrap_or(150.);
        let mut slider = Slider::new("preview-scale", value.start)
            .limits(50., 150.)
            .step(10.)
            .disabled(disabled)
            .vertical(vertical)
            .on_change(cx.listener(|host, next: &SliderValue, _, cx| {
                host.state::<Option<SliderValue>>(cx)
                    .update(cx, |value, _| *value = Some(*next));
                host.log(status(next.start, next.end));
                cx.notify();
            }));
        if range {
            slider = slider.upper_thumb(end);
        }
        div()
            .flex()
            .flex_col()
            .gap_4()
            .w(px(if vertical { 120. } else { 384. }).min(window.viewport_size().width * 0.85))
            .when(vertical, |s| s.items_center().h(px(252.)))
            .child(Label::new("Preview scale").render(host.theme()))
            .child(
                slider
                    .render(host.theme(), window, cx)
                    .debug_selector(|| "preview-scale".into())
                    .aria_label("Preview scale"),
            )
            .child(
                div()
                    .meta_text()
                    .text_color(host.theme().muted_foreground)
                    .child(status(value.start, range.then_some(end))),
            )
    },
);

fn status(start: f32, end: Option<f32>) -> String {
    end.map_or_else(|| format!("{start}%"), |end| format!("{start}% – {end}%"))
}

#[cfg(all(test, debug_assertions))]
mod tests;
