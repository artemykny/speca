use crate::{Gallery, catalog::Preview};
use gpui::{
    Bounds, Context, Div, Hsla, Stateful, Window, canvas, div, fill, point, prelude::*, px, size,
};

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

impl Gallery {
    pub fn stage(&self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let story = self.story.definition;
        // Reset window-local editor, popup and scroll state along with the story model.
        let preview_id = ("preview", self.story.state::<()>(cx).entity_id());
        let preview = window.with_element_namespace(preview_id, |window| match story.preview {
            Preview::Component(render) => render(self, window, cx),
            Preview::Application(example) => {
                example.render(&self.story.example, self.story.case, t, cx)
            }
        });
        let content = div()
            .id(preview_id)
            .font_family(components::FONT_FAMILY)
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

impl fixtures::previews::Host for Gallery {
    fn theme(&self) -> components::Theme {
        self.theme
    }

    fn case(&self) -> usize {
        self.story.case
    }

    fn value_or(&self, key: &'static str, initial: usize) -> usize {
        self.story.value_or(key, initial)
    }

    fn set(&mut self, key: &'static str, value: usize) {
        self.story.set(key, value);
    }

    fn log(&mut self, message: impl Into<String>) {
        self.story.log(message);
    }

    fn state_with<T: 'static>(
        &self,
        cx: &mut gpui::App,
        init: impl FnOnce() -> T,
    ) -> gpui::Entity<T> {
        self.story.state_with(cx, init)
    }
}
