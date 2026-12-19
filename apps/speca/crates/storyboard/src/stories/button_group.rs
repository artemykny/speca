use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Button, ButtonGroup, ButtonSize, ButtonVariant, Icon, Orientation};
use gpui::{AnyElement, Context, Window, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Button group",
    Icon::Button,
    "Group related actions around a shared value.",
    render,
)
.controls(&[Control::Toggle("Vertical", false)]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let zoom = gallery.story.value_or("Zoom", 100);
    let action = |id, label, icon, next: usize| {
        Button::new(id, label)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .icon(icon)
            .disabled(!(50..=150).contains(&next))
            .on_click(cx.listener(move |gallery, _, _, cx| {
                gallery.story.set("Zoom", next);
                gallery.story.log(format!("Zoom {next}%"));
                cx.notify();
            }))
    };
    ButtonGroup::new("zoom-controls")
        .orientation(if gallery.story.enabled("Vertical") {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        })
        .button_with(action("out", "Zoom out", Icon::Minus, zoom - 10), |s| {
            s.debug_selector(|| "zoom-out".into())
        })
        .text(format!("{zoom}%"))
        .button(action("in", "Zoom in", Icon::Plus, zoom + 10))
        .render(t)
        .debug_selector(|| "zoom-group".into())
        .aria_label("Zoom controls")
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn joined_buttons_fill_the_group_across_both_orientations(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Button group");
    let size = gpui::px(components::Theme::CONTROL_HEIGHT);
    let group = cx.debug_bounds("zoom-group").unwrap();
    assert_eq!(group.size.height, size);
    assert_eq!(
        cx.debug_bounds("zoom-out").unwrap().size,
        gpui::size(size, size)
    );
    gallery.update(cx, |g, cx| {
        g.story.set("Vertical", 1);
        cx.notify();
    });
    cx.run_until_parked();
    let group = cx.debug_bounds("zoom-group").unwrap();
    let button = cx.debug_bounds("zoom-out").unwrap();
    assert_eq!(button.size, gpui::size(group.size.width, size));
    assert_eq!(group.size.height, size * 3.);
}
