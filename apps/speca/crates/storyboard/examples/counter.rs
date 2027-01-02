use gpui::{AnyElement, Context, Window, div, prelude::*};
use storyboard::{Catalog, Control, Gallery, Host, Story};

struct Examples;

impl Catalog for Examples {
    type Icon = ();
    type Before = Gallery<Self>;
    const STORIES: &'static [Story<Self>] =
        &[
            Story::component("Counter", (), "Click to increment the count.", counter)
                .cases(&["Empty", "Populated"])
                .controls(&[Control::Toggle("Double step", false)]),
        ];
}

fn counter<H: Host>(host: &H, _: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let count = host.value_or("Count", host.case() * 10);
    let step = if host.enabled("Double step") { 2 } else { 1 };
    div()
        .id("counter")
        .debug_selector(|| "counter".into())
        .tab_index(0)
        .cursor_pointer()
        .rounded_md()
        .p_3()
        .bg(host.palette().primary)
        .text_color(host.palette().primary_foreground)
        .child(format!("Count {count}"))
        .on_click(cx.listener(move |host, _, _, cx| {
            host.set("Count", count + step);
            host.log(format!("Added {step}"));
            cx.notify();
        }))
        .into_any_element()
}

fn main() -> anyhow::Result<()> {
    storyboard::run::<Examples>()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn uses_the_public_api_without_a_review_project(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::<Examples>::new);
    cx.run_until_parked();
    assert!(cx.debug_bounds("section-Components").is_some());
    for tool in [
        "section-Screens",
        "Compare",
        "sidebar-rebuild",
        "filter-Changed",
    ] {
        assert!(cx.debug_bounds(tool).is_none());
    }
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let bounds = cx.debug_bounds(id).expect(id);
        cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    };
    click(cx, "control-Double step");
    click(cx, "counter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.value("Count"), 2);
        assert_eq!(g.story.actions[0], "Added 2");
    });
    click(cx, "case-Populated");
    click(cx, "counter");
    gallery.read_with(cx, |g, _| assert_eq!(g.value("Count"), 11));
    click(cx, "reset-preview");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.case(), 1);
        assert!(g.story.actions.is_empty());
    });
}
