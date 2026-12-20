use super::Host;
use components::{AspectRatio, UiText};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let (label, ratio) = [("16:9", 16. / 9.), ("4:3", 4. / 3.), ("1:1", 1.)][host.value("Ratio")];
    AspectRatio::new(ratio)
        .render()
        .w(px(448.))
        .max_w_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .bg(t.muted)
        .ui_text()
        .text_color(t.muted_foreground)
        .child(format!("{label} preview"))
        .into_any_element()
}
