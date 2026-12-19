use crate::{Gallery, catalog::Story};
use components::{Icon, ScrollArea, UiText};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Scroll area",
    Icon::ArrowDown,
    "Scroll through a list with the wheel, keyboard or scrollbar.",
    render,
)
.passive();

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let handle = gallery.story.state::<gpui::ScrollHandle>(cx);
    let files = div()
        .p_2()
        .ui_text()
        .child(
            div()
                .px(px(6.))
                .py_1()
                .meta_text()
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.muted_foreground)
                .child("Changed files"),
        )
        .children(
            super::left_sidebar::ENTRIES
                .iter()
                .filter(|path| !path.ends_with('/'))
                .map(|&path| {
                    div()
                        .flex()
                        .items_center()
                        .h(px(24.))
                        .px(px(6.))
                        .gap(px(6.))
                        .child(Icon::FileText.render(14., t.muted_foreground))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .child(super::left_sidebar::file_name(path)),
                        )
                }),
        );
    ScrollArea::new("files", handle.read(cx))
        .child(files)
        .render(t, window, cx)
        .aria_label("Changed files")
        .w(px(288.))
        .bg(t.sidebar)
        .h(px(256.))
        .max_h_full()
        .border_1()
        .border_color(t.border)
        .rounded_lg()
        .into_any_element()
}
