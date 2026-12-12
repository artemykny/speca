use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Label, Slider, SliderValue};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Slider",
    Icon::Toggle,
    "Adjust the preview scale in ten percent steps.",
    render,
)
.controls(&[
    Control::Toggle("Disabled", false),
    Control::Toggle("Vertical", false),
    Control::Toggle("Range", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let vertical = gallery.story.enabled("Vertical");
    let range = gallery.story.enabled("Range");
    let value = gallery
        .story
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
        .disabled(gallery.story.enabled("Disabled"))
        .vertical(vertical)
        .on_change(cx.listener(|gallery, next: &SliderValue, _, cx| {
            gallery
                .story
                .state::<Option<SliderValue>>(cx)
                .update(cx, |value, _| *value = Some(*next));
            gallery.story.log(status(next.start, next.end));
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
        .child(Label::new("Preview scale").render(gallery.theme))
        .child(
            slider
                .render(gallery.theme, window, cx)
                .debug_selector(|| "preview-scale".into())
                .aria_label("Preview scale"),
        )
        .child(
            div()
                .text_color(gallery.theme.muted_foreground)
                .child(status(value.start, range.then_some(end))),
        )
        .into_any_element()
}

fn status(start: f32, end: Option<f32>) -> String {
    end.map_or_else(|| format!("{start}%"), |end| format!("{start}% – {end}%"))
}
