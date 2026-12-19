use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Icon, Tree, TreeItem};
use gpui::{AnyElement, Context, ScrollHandle, Window, prelude::*, px};

const PAGES: &[&str] = &["Payment form", "Receipt", "Order history"];

pub(super) const STORY: Story = Story::component(
    "Tree",
    Icon::Folder,
    "Use the arrow keys to browse a hierarchy and Enter to select a page.",
    render,
)
.controls(&[
    Control::Toggle("Expanded", true),
    Control::Choice("Selected page", PAGES, 0),
]);

fn render(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = g.theme;
    let expanded = g.story.enabled("Expanded");
    let selected = g.story.value("Selected page");
    let checkout = TreeItem::new("checkout", "Checkout", 0)
        .icon(Icon::Folder, t.chart[1])
        .selected(!expanded && selected < 2)
        .branch(
            expanded,
            cx.listener(move |g, _, _, cx| {
                g.story.set("Expanded", (!expanded).into());
                g.story.log(if expanded {
                    "Collapsed Checkout"
                } else {
                    "Expanded Checkout"
                });
                cx.notify();
            }),
        );
    let mut items = vec![checkout];
    for (index, &name) in PAGES.iter().enumerate() {
        let nested = index < 2;
        if nested && !expanded {
            continue;
        }
        items.push(
            TreeItem::new(name, name, nested.into())
                .icon(Icon::FileText, t.muted_foreground)
                .selected(index == selected)
                .on_activate(cx.listener(move |g, _, _, cx| {
                    g.story.set("Selected page", index);
                    g.story.log(format!("Selected {name}"));
                    cx.notify();
                })),
        );
    }
    let scroll = g.story.state::<ScrollHandle>(cx);
    Tree::new("pages", scroll.read(cx), items)
        .render(t, window, cx)
        .aria_label("Pages")
        .w(px(288.))
        .bg(t.sidebar)
        .rounded_lg()
        .into_any_element()
}

#[cfg(test)]
#[gpui::test]
fn arrows_follow_visible_rows_and_enter_activates_the_focused_page(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    let enter = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
    };
    cx.simulate_keystrokes("left left down");
    gallery.read_with(cx, |g, _| {
        assert!(!g.story.enabled("Expanded"));
        assert_eq!(g.story.value("Selected page"), 0);
    });
    enter(cx);
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Selected page"), 2));
    cx.simulate_keystrokes("home right end up");
    enter(cx);
    gallery.read_with(cx, |g, _| {
        assert!(g.story.enabled("Expanded"));
        assert_eq!(g.story.value("Selected page"), 1);
    });
}
