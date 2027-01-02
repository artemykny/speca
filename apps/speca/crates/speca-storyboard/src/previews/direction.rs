use super::Host;
use components::{Direction, RadioGroup, UiText};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    div()
        .flex()
        .flex_col()
        .ui_text()
        .gap_4()
        .children(
            [
                (Direction::Ltr, "Left to right"),
                (Direction::Rtl, "Right to left"),
            ]
            .map(|(dir, label)| {
                let options = ["Draft", "Approved"];
                dir.column()
                    .gap_3()
                    .w(px(320.))
                    .rounded_lg()
                    .border_1()
                    .border_color(t.border)
                    .p_3()
                    .child(div().font_weight(FontWeight::MEDIUM).child(label))
                    .child(
                        RadioGroup::new(label, options, host.value(label))
                            .rtl(dir.is_rtl())
                            .on_select(cx.listener(move |host, index: &usize, _, cx| {
                                host.set(label, *index);
                                host.log(format!("{label} • {}", options[*index]));
                                cx.notify();
                            }))
                            .render(t)
                            .w_full()
                            .aria_label(format!("{label} status")),
                    )
            }),
        )
        .into_any_element()
}
