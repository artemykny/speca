use super::Host;
use components::Progress;
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let step = host.value("Progress");
    let progress = Progress::new("review", (step * 25) as f32).label("Files reviewed");
    let progress = if host.enabled("File count") {
        progress.value_text(format!("{step} of 4"))
    } else {
        progress.show_value(true)
    };
    progress
        .render(host.theme())
        .w(px(384.))
        .max_w_full()
        .into_any_element()
}
