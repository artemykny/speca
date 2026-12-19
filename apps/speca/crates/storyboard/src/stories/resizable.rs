use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Orientation, Resizable, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Resizable",
    Icon::PanelLeft,
    "Drag the divider or use the arrow keys to resize each panel.",
    render,
)
.controls(&[
    Control::Toggle("Vertical", false),
    Control::Toggle("Handle", true),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let vertical = gallery.story.enabled("Vertical");
    let panel = |label: &'static str| {
        div()
            .size_full()
            .flex()
            .ui_text()
            .p_3()
            .items_center()
            .justify_center()
            .child(
                div()
                    .min_w_0()
                    .debug_selector(|| label.to_string())
                    .child(label),
            )
    };
    let percentage = gallery.story.value_or("Split", 35);
    Resizable::new(
        "split",
        percentage as f32 / 100.,
        panel("Files"),
        panel("Change preview"),
    )
    .orientation(if vertical {
        Orientation::Vertical
    } else {
        Orientation::Horizontal
    })
    .minimums(0.2, 0.3)
    .grip(gallery.story.enabled("Handle"))
    .on_resize(cx.listener(|gallery, fraction: &f32, _, cx| {
        let pct = (fraction * 100.).round() as usize;
        if pct != gallery.story.value_or("Split", 35) {
            gallery.story.set("Split", pct);
            gallery.story.log(format!("Files {pct}%"));
            cx.notify();
        }
    }))
    .render(t, window, cx)
    .w(px(if vertical { 200. } else { 512. }).min(window.viewport_size().width * 0.85))
    .debug_selector(|| "resize-example".into())
    .h(px(256.))
    .max_w_full()
    .max_h_full()
    .border_1()
    .border_color(t.border)
    .rounded_lg()
    .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn resizable_panel_labels_fit_at_both_limits(cx: &mut gpui::TestAppContext) {
    let (_, cx) = crate::tests::focus_story(cx, "Resizable");
    for (key, label) in [("home", "Files"), ("end", "Change preview")] {
        cx.simulate_keystrokes(key);
        let text = cx.debug_bounds(label).unwrap();
        assert_eq!(text.size.height, px(19.), "{label} should fit on one line");
    }
}
