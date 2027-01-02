use crate::{Catalog, Gallery};
use gpui::{
    Bounds, Context, Div, Hsla, Stateful, Window, canvas, div, fill, point, prelude::*, px, size,
};

pub(super) const SOURCE: &str = file!();

fn dots(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut y = bounds.top() + px(10.);
            while y < bounds.bottom() {
                let mut x = bounds.left() + px(10.);
                while x < bounds.right() {
                    let dot = Bounds::new(point(x, y), size(px(1.5), px(1.5)));
                    window.paint_quad(fill(dot, color).corner_radii(px(0.75)));
                    x += px(18.);
                }
                y += px(18.);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

impl<C: Catalog> Gallery<C> {
    pub(crate) fn stage(&self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let story = self.story.definition;
        // Reset window-local editor, popup and scroll state along with the story model.
        let preview_id = ("preview", self.story.state::<()>(cx).entity_id());
        let render = self.story.renderer();
        let preview = window.with_element_namespace(preview_id, |window| render(self, window, cx));
        let content = div()
            .id(preview_id)
            .when_some(t.font_family, |content, family| content.font_family(family))
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden();
        if story.full {
            content.child(preview)
        } else {
            // Let tall examples grow from the top instead of clipping the first row.
            content
                .when(self.grid, |s| {
                    s.bg(t.sidebar.opacity(0.55))
                        .child(dots(t.muted_foreground.opacity(0.22)))
                })
                .child(
                    div()
                        .id("component-viewport")
                        .size_full()
                        .overflow_y_scroll()
                        .debug_selector(|| "preview-viewport".into())
                        .child(
                            div()
                                .min_h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .px_4()
                                .py(px(6.))
                                .debug_selector(|| "preview-content".into())
                                .child(preview),
                        ),
                )
        }
    }
}
