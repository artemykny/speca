use components::{Empty, Icon, Theme, UiText};
use gpui::{Div, Role, container_query, div, prelude::*, px};

/// Show the size of the slot, leaving its placement and dimensions to its parent.
pub fn placeholder(label: &'static str, icon: Icon, theme: Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .bg(theme.muted.opacity(0.35))
        .debug_selector(move || format!("slot-{label}"))
        .child(
            container_query(move |size, _, _| {
                let dimensions = format!(
                    "{:.0} × {:.0}",
                    f32::from(size.width),
                    f32::from(size.height)
                );
                let content = if size.height >= px(100.) {
                    Empty::new(label)
                        .compact(true)
                        .icon(icon)
                        .description(dimensions)
                        .render(theme)
                } else {
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.))
                        .ui_text()
                        .when(size.width >= px(110.), |s| {
                            s.child(icon.render(14., theme.muted_foreground))
                        })
                        .child(div().truncate().child(label))
                        .when(size.width >= px(240.), |s| {
                            s.child(
                                div()
                                    .meta_text()
                                    .text_color(theme.muted_foreground)
                                    .child(dimensions),
                            )
                        })
                };
                content
                    .id(label)
                    .role(Role::Group)
                    .aria_label(label)
                    .debug_selector(|| "structure-placeholder".into())
                    .size_full()
            })
            .flex_1()
            .min_h_0()
            .min_w_0(),
        )
}
