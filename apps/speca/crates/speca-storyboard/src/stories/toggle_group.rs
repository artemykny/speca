use crate::{Story, previews::Host};
use components::{Icon, Orientation, Toggle, ToggleGroup, ToggleVariant, UiText};
use gpui::{div, prelude::*, px};
use storyboard::{Host as _, component, options};

pub(super) const STORY: Story = component!(
    "Toggle group",
    Icon::TextAlignCenter,
    "Choose an alignment and see its effect on the text.",
    { alignment: Alignment::Left, joined: false, vertical: false },
    |host, window, cx| {
        let t = host.theme();

        let controls = options::<Alignment>().enumerate().map(|(i, (value, _))| {
            let (label, icon) = match value {
                Alignment::Left => ("Align left", Icon::TextAlignLeft),
                Alignment::Center => ("Align center", Icon::TextAlignCenter),
                Alignment::Right => ("Align right", Icon::TextAlignRight),
            };
            Toggle::new(i, label, value == alignment)
                .icon(icon)
                .on_click(cx.listener(move |host, _, _, cx| {
                    host.set("Alignment", i);
                    host.log(label);
                    cx.notify();
                }))
        });
        let group = ToggleGroup::new("alignment", controls);
        let group = if joined { group.spacing(0.) } else { group };
        div()
            .flex()
            .flex_col()
            .w(px(384.).min(window.viewport_size().width * 0.85))
            .items_start()
            .gap_4()
            .child(
                group
                    .variant(ToggleVariant::Outline)
                    .orientation(if vertical {
                        Orientation::Vertical
                    } else {
                        Orientation::Horizontal
                    })
                    .render(t)
                    .aria_label("Text alignment"),
            )
            .child(
                div()
                    .w_full()
                    .rounded(px(components::Theme::RADIUS_LG))
                    .border_1()
                    .border_color(t.border)
                    .p_3()
                    .ui_text()
                    .when(alignment == Alignment::Center, |s| s.text_center())
                    .when(alignment == Alignment::Right, |s| s.text_right())
                    .child("Preview text"),
            )
    },
);

#[derive(Clone, Copy, PartialEq, Eq, strum::VariantArray, strum::VariantNames)]
enum Alignment {
    Left,
    Center,
    Right,
}

#[cfg(test)]
mod tests;
