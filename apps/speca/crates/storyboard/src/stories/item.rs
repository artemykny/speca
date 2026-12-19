use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{
    Button, ButtonSize, ButtonVariant, Icon, Item, ItemMedia, ItemSize, ItemVariant, UiText,
};
use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Item",
    Icon::File,
    "Combine a summary with an action for one item.",
    render,
)
.controls(&[
    Control::Choice("Variant", &["Default", "Outline", "Muted"], 1),
    Control::Choice("Size", &["Default", "Small", "Extra small"], 0),
    Control::Toggle("Reviewed", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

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
