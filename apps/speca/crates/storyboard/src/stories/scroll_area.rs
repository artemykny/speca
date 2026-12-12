use crate::{Gallery, catalog::Story};
use components::{Icon, ScrollArea, Separator};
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
        .p_4()
        .child(
            div()
                .mb_4()
                .font_weight(FontWeight::MEDIUM)
                .child("Changed files"),
        )
        .children((1..=20).map(|i| {
            div()
                .child(div().py_2().child(format!("document-{i}.md")))
                .when(i < 20, |s| s.child(Separator::new().render(t)))
        }));
    ScrollArea::new("files", handle.read(cx))
        .child(files)
        .render(t, window, cx)
        .aria_label("Changed files")
        .w(px(384.))
        .h(px(256.))
        .max_h_full()
        .border_1()
        .border_color(t.border)
        .rounded_lg()
        .into_any_element()
}
