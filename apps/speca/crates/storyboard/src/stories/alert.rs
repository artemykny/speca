use crate::{Gallery, catalog::Story};
use components::{Alert, AlertVariant, Icon};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Alert",
    Icon::Info,
    "Communicate a status or a problem that needs attention.",
    render,
)
.passive();

fn render(gallery: &Gallery, window: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    div()
        .flex()
        .flex_col()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .gap_2()
        .child(
            Alert::new("ready", "Ready for review")
                .description("Your draft contains three updated files.")
                .icon(Icon::Info)
                .render(t),
        )
        .child(
            Alert::new("error", "Could not save")
                .variant(AlertVariant::Destructive)
                .description("Check your connection and try again.")
                .icon(Icon::Warning)
                .render(t),
        )
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn wide_actions_leave_room_for_the_description(cx: &mut gpui::TestAppContext) {
    struct WithAction;
    impl Render for WithAction {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let t = components::Theme::light();
            Alert::new("ready", "Ready for review")
                .description("Your draft contains three updated files.")
                .icon(Icon::Info)
                .action(
                    components::Button::new("review", "Review changes")
                        .render(t)
                        .debug_selector(|| "review".into()),
                )
                .render(t)
                .w(px(395.))
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| WithAction);
    let body = cx.debug_bounds("alert-body").unwrap();
    let action = cx.debug_bounds("review").unwrap();
    assert!(body.right() < action.left());
}
