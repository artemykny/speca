use crate::Gallery;
use gpui::{
    AnyElement, ClipboardItem, Context, Div, FontWeight, Hsla, Role, Window, container_query, div,
    prelude::*, px,
};
use std::time::Duration;

fn hex(color: Hsla) -> String {
    let rgb = color.to_rgb();
    let [r, g, b] = [rgb.r, rgb.g, rgb.b].map(|v| (v * 255.).round() as u8);
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn label(name: &'static str, detail: String, color: Hsla) -> Div {
    div()
        .flex()
        .flex_col()
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(14.))
        .child(name)
        .child(div().text_size(px(12.)).text_color(color).child(detail))
}

pub(super) fn colors(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let groups: &[(&str, &[(&str, Hsla)])] = &[
        (
            "Surfaces",
            &[
                ("background", t.background),
                ("card", t.card),
                ("popover", t.popover),
                ("sidebar", t.sidebar),
            ],
        ),
        (
            "Content & controls",
            &[
                ("foreground", t.foreground),
                ("muted-foreground", t.muted_foreground),
                ("primary", t.primary),
                ("secondary", t.secondary),
                ("accent", t.accent),
                ("border", t.border),
                ("input", t.input),
                ("ring", t.ring),
            ],
        ),
        ("Feedback", &[("destructive", t.destructive)]),
    ];

    let mut sections = Vec::new();
    let mut index = 0;
    for &(heading, colors) in groups {
        let mut grid = div().grid().gap_5();
        for &(name, color) in colors {
            index += 1;
            let value = hex(color);
            let copied = gallery.story.value("copied") == index;
            let swatch = div()
                .id(name)
                .role(Role::Button)
                .aria_label(format!("Copy {name} {value}"))
                .tab_index(0)
                .cursor_pointer()
                .min_w_0()
                .text_size(px(12.))
                .text_color(t.muted_foreground)
                .hover(|s| s.text_color(t.foreground))
                .focus_visible(|s| s.bg(t.accent).text_color(t.foreground))
                .child(
                    div()
                        .h(px(80.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(t.border)
                        .mb_2()
                        .bg(color),
                )
                .child(div().child(name))
                .child(div().child(if copied {
                    "Copied".to_owned()
                } else {
                    value.clone()
                }))
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                    gallery.story.set("copied", index);
                    cx.notify();
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(Duration::from_secs(1)).await;
                        let _ = this.update(cx, |gallery, cx| {
                            if gallery.story.value("copied") == index {
                                gallery.story.set("copied", 0);
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                }));
            grid = grid.child(swatch);
        }
        sections.push((heading, grid));
    }
    container_query(move |size, _, _| {
        let columns = if size.width < px(640.) { 2 } else { 4 };
        let mut list = div().px_6().max_w(px(896.)).w_full().pb_6().flex_none();
        for (heading, grid) in sections {
            list = list
                .child(
                    div()
                        .pt_6()
                        .pb_4()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(heading),
                )
                .child(grid.grid_cols(columns));
        }
        div()
            .id("colors")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .child(list)
    })
    .into_any_element()
}

pub(super) fn typography(
    gallery: &Gallery,
    _: &mut Window,
    _: &mut Context<Gallery>,
) -> AnyElement {
    let t = gallery.theme;
    let styles = [
        ("Title", 24., FontWeight::SEMIBOLD, "Workspace"),
        ("Heading", 18., FontWeight::SEMIBOLD, "Login requirements"),
        (
            "Body",
            14.,
            FontWeight::NORMAL,
            "Sign in with your work email.",
        ),
        ("Label", 14., FontWeight::MEDIUM, "Review changes"),
        ("Caption", 12., FontWeight::NORMAL, "Updated 2 minutes ago"),
    ];
    let mut list = div().px_6().py_2();
    for (name, size, weight, text) in styles {
        list = list.child(
            div()
                .flex()
                .items_center()
                .py_5()
                .when(name != "Title", |s| s.border_t_1().border_color(t.border))
                .child(
                    label(name, format!("{size}px / {}", weight.0), t.muted_foreground)
                        .w(px(152.))
                        .flex_none(),
                )
                .child(
                    div()
                        .font_weight(weight)
                        .text_size(px(size))
                        .line_height(px(size * 1.4))
                        .child(text),
                ),
        );
    }
    div()
        .id("typography")
        .size_full()
        .overflow_y_scroll()
        .child(list)
        .into_any_element()
}
