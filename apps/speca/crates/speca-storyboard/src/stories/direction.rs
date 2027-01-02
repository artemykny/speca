use crate::{Story, previews::Host};
use components::{Direction, Icon, RadioGroup, UiText};
use gpui::{FontWeight, div, prelude::*, px};
use storyboard::{component, mock};

const OPTIONS: [&str; 2] = ["Draft", "Approved"];
const LTR: &str = "Left to right";
const RTL: &str = "Right to left";

pub(super) const STORY: Story = component!(
    "Direction",
    Icon::ArrowRight,
    "Compare the layout and navigation of left-to-right and right-to-left controls.",
    {
        left_to_right: choice(&OPTIONS, 0),
        right_to_left: choice(&OPTIONS, 0),
    },
    |host, _, cx| {
        let t = host.theme();
        let example = |dir: Direction, label: &'static str, group: RadioGroup| {
            dir.column()
                .gap_3()
                .w(px(320.))
                .rounded_lg()
                .border_1()
                .border_color(t.border)
                .p_3()
                .child(div().font_weight(FontWeight::MEDIUM).child(label))
                .child(
                    group
                        .rtl(dir.is_rtl())
                        .render(t)
                        .w_full()
                        .aria_label(format!("{label} status")),
                )
        };
        div()
            .flex()
            .flex_col()
            .ui_text()
            .gap_4()
            .child(example(
                Direction::Ltr,
                LTR,
                RadioGroup::new(LTR, OPTIONS, left_to_right)
                    .on_select(mock!(cx, on_select => select(left_to_right))),
            ))
            .child(example(
                Direction::Rtl,
                RTL,
                RadioGroup::new(RTL, OPTIONS, right_to_left)
                    .on_select(mock!(cx, on_select => select(right_to_left))),
            ))
    },
);
