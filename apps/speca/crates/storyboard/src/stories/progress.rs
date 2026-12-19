use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Button, ButtonVariant, Icon, Progress};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Progress",
    Icon::Layers,
    "Show how much of a task is complete.",
    render,
)
.controls(&[
    Control::Choice("Progress", &["0%", "25%", "50%", "75%", "100%"], 1),
    Control::Toggle("File count", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let value = gallery.story.value("Progress") * 25;
    let progress = Progress::new("review", value as f32).label("Files reviewed");
    let progress = if gallery.story.enabled("File count") {
        progress.value_text(format!("{} of 4", value / 25))
    } else {
        progress.show_value(true)
    };
    div()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_4()
        .child(progress.render(t))
        .child(
            Button::new(
                "next",
                if value == 100 {
                    "Reset"
                } else {
                    "Review next file"
                },
            )
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(move |gallery, _, _, cx| {
                let next = (value + 25) % 125;
                gallery.story.set("Progress", next / 25);
                gallery.story.log(format!("{next}% reviewed"));
                cx.notify();
            }))
            .render(t),
        )
        .into_any_element()
}
