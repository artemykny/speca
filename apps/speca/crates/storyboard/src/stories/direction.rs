use crate::{Gallery, catalog::Story};
use components::{Direction, Icon, RadioGroup, UiText};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Direction",
    Icon::ArrowRight,
    "Compare the layout and navigation of left-to-right and right-to-left controls.",
    render,
);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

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
                        RadioGroup::new(label, options, gallery.story.value(label))
                            .rtl(dir.is_rtl())
                            .on_select(cx.listener(move |gallery, index: &usize, _, cx| {
                                gallery.story.set(label, *index);
                                gallery.story.log(format!("{label} • {}", options[*index]));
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
