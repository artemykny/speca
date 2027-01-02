use components::{
    Icon, Input, OverlayAlign, OverlaySide, Placement, Popover, Slider, SliderValue, Theme,
};
use gpui::{
    Along, App, Axis, Div, FontWeight, Pixels, Role, Size, Stateful, Window, div, prelude::*, px,
};
use storyboard::SizeMenu;

fn dimension(value: Pixels) -> String {
    format!("{:.0}", f32::from(value))
}

fn row() -> Div {
    div().flex().flex_none().items_center()
}

pub(super) fn render(
    t: Theme,
    trigger: Stateful<Div>,
    menu: SizeMenu,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let resize = menu.resize.clone();
    let reset = row()
        .id("auto-size")
        .role(Role::Button)
        .aria_label("Reset preview size")
        .tab_index(0)
        .cursor_pointer()
        .rounded(px(7.))
        .hover(|s| s.bg(t.secondary))
        .focus_visible(|s| s.bg(t.accent).text_color(t.primary))
        .debug_selector(|| "reset-size".into())
        .h(px(28.))
        .px_2()
        .gap(px(5.))
        .text_size(px(13.))
        .child(Icon::Reset.render(14., t.muted_foreground))
        .child("Reset")
        .on_click(move |_, window, cx| resize(&Size::default(), window, cx));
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
        .child(size_field(&menu, t, Axis::Horizontal, window, cx))
        .child(size_field(&menu, t, Axis::Vertical, window, cx));
    Popover::new("preview-size-menu", trigger, fields)
        .compact(px(278.), "Preview size")
        .placement(Placement {
            align: if menu.align_start {
                OverlayAlign::Start
            } else {
                OverlayAlign::End
            },
            ..Placement::new(OverlaySide::Bottom)
        })
        .render(t, window, cx)
        .flex_none()
}

fn size_field(menu: &SizeMenu, t: Theme, axis: Axis, window: &mut Window, cx: &mut App) -> Div {
    let (id, label) = match axis {
        Axis::Horizontal => ("preview-width", "Width"),
        Axis::Vertical => ("preview-height", "Height"),
    };
    let requested = menu.requested;
    let value = requested.along(axis);
    let resize = menu.resize.clone();
    let available = menu.available.along(axis).round();
    let input = Input::new(id, value.map(dimension).unwrap_or_default())
        .placeholder(format!("Auto ({})", dimension(available)))
        .on_change(move |text: &String, window, cx| {
            let next = text
                .trim()
                .parse::<std::num::NonZeroU16>()
                .ok()
                .map(|n| px(n.get().into()));
            if text.is_empty() || next.is_some() {
                resize(&requested.apply_along(axis, |_| next), window, cx);
            }
        })
        .render(t, window, cx)
        .aria_label(format!("{label} in pixels"))
        .debug_selector(move || id.into())
        .h(px(30.))
        .w(px(108.));
    let resize = menu.resize.clone();
    let slider = Slider::new((id, 0usize), value.unwrap_or(available).into())
        .limits(1., f32::from(available).max(2.))
        .on_change(move |next: &SliderValue, window, cx| {
            resize(
                &requested.apply_along(axis, |_| Some(px(next.start))),
                window,
                cx,
            );
        })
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
