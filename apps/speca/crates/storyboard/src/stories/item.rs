use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{
    Button, ButtonSize, ButtonVariant, Collapsible, Icon, Item, ItemMedia, ItemSize, ItemVariant,
    UiText,
};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Item",
    Icon::File,
    "Combine a summary with an action for one item.",
    render,
)
.cases(&["Playground", "Selectable rows"])
.controls(&[
    Control::Choice("Variant", &["Default", "Outline", "Muted"], 1),
    Control::Choice("Size", &["Default", "Small", "Extra small"], 0),
    Control::Toggle("Reviewed", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    if gallery.story.case == 1 {
        let open = gallery.story.value_or("Expanded", 1) != 0;
        let selected = gallery.story.value("Selected");
        let heading = Collapsible::new("plans", "Plans", open)
            .on_change(cx.listener(|g, expanded: &bool, _, cx| {
                g.story.set("Expanded", (*expanded).into());
                g.story.log(if *expanded {
                    "Expanded plans"
                } else {
                    "Collapsed plans"
                });
                cx.notify();
            }))
            .render_compact_trigger(t);
        return div()
            .flex()
            .flex_col()
            .w(px(288.).min(window.viewport_size().width * 0.85))
            .p(px(6.))
            .gap(px(1.))
            .compact_text()
            .bg(t.sidebar)
            .rounded_lg()
            .child(heading)
            .when(open, |s| {
                s.children(
                    ["Guest checkout", "Cart totals"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, name)| {
                            let item = if i == 0 {
                                Item::compact(name, Icon::FileText, t.blue())
                                    .description("Ready for review")
                            } else {
                                Item::compact(name, Icon::CheckCircle, t.chart[2]).action(
                                    div()
                                        .compact_meta_text()
                                        .text_color(t.muted_foreground)
                                        .child("Done"),
                                )
                            };
                            item.render_selectable(name, selected == i, t)
                                .debug_selector(move || format!("plan-{i}"))
                                .on_click(cx.listener(move |g, _, _, cx| {
                                    g.story.set("Selected", i);
                                    g.story.log(format!("Selected {name}"));
                                    cx.notify();
                                }))
                        }),
                )
            })
            .into_any_element();
    }

    let reviewed = gallery.story.enabled("Reviewed");
    let status = if reviewed {
        "Reviewed."
    } else {
        "Awaiting review."
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(448.).min(window.viewport_size().width * 0.85))
        .child(
            Item::new("Update navigation")
                .variant(
                    [
                        ItemVariant::Default,
                        ItemVariant::Outline,
                        ItemVariant::Muted,
                    ][gallery.story.value("Variant")],
                )
                .size(
                    [ItemSize::Default, ItemSize::Small, ItemSize::ExtraSmall]
                        [gallery.story.value("Size")],
                )
                .media(ItemMedia::Icon(Icon::FileText))
                .description("Three files are ready for review.")
                .action(
                    Button::new("review", if reviewed { "Undo" } else { "Mark reviewed" })
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(move |gallery, _, _, cx| {
                            gallery.story.set("Reviewed", usize::from(!reviewed));
                            gallery.story.log(if reviewed {
                                "Undid review"
                            } else {
                                "Marked reviewed"
                            });
                            cx.notify();
                        }))
                        .render(t),
                )
                .render(t),
        )
        .child(
            div()
                .id("status")
                .role(Role::Status)
                .aria_label(status)
                .meta_text()
                .text_color(t.muted_foreground)
                .child(status),
        )
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn compact_rows_keep_their_height_when_selected(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
    gallery.update(cx, |g, cx| {
        g.story = crate::catalog::StoryState::new(&STORY, 1);
        cx.notify();
    });
    cx.run_until_parked();
    let first = cx.debug_bounds("plan-0").unwrap();
    let second = cx.debug_bounds("plan-1").unwrap();
    assert_eq!(first.size.height, px(40.));
    assert_eq!(second.size.height, px(22.));
    cx.simulate_click(second.center(), gpui::Modifiers::none());
    gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Selected"), 1));
    assert_eq!(cx.debug_bounds("plan-0"), Some(first));
    assert_eq!(cx.debug_bounds("plan-1"), Some(second));
}
