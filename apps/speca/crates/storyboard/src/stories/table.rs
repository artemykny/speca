use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Badge, BadgeVariant, Icon, Table, TableRow};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Table",
    Icon::Table,
    "Compare workspace entities and their review status.",
    render,
)
.controls(&[Control::Choice(
    "Selected row",
    &["First", "Second", "Third", "None"],
    3,
)]);

fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let mut table =
        Table::new("entities", ["Entity", "Type", "Status"]).caption("Workspace entities");
    for (i, (name, kind, status, variant)) in [
        ("Checkout", "Feature", "Approved", BadgeVariant::Default),
        (
            "Payment form",
            "Screen",
            "Needs review",
            BadgeVariant::Outline,
        ),
        (
            "Billing address",
            "Component",
            "In progress",
            BadgeVariant::Accent,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (icon, tint) = super::right_sidebar::kind_icon(kind, t);
        table = table.row(
            TableRow::new()
                .selected(i == gallery.story.value("Selected row"))
                .aria_label(format!("Select {name}"))
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.story.set("Selected row", i);
                    gallery.story.log(format!("Selected {name}"));
                    cx.notify();
                }))
                .cell(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(icon.render(14., tint))
                        .child(name),
                )
                .cell(kind)
                .cell(Badge::new(status).variant(variant).render(t)),
        );
    }
    table
        .render(t)
        .max_w(px(672.))
        .debug_selector(|| "entities-table".into())
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::catalog::StoryState;
    use gpui::{TestAppContext, size};

    #[gpui::test]
    fn select_rows_by_click_and_keyboard(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, STORY.name);
        let row = cx.debug_bounds("table-row-1").unwrap();
        cx.simulate_click(row.center(), gpui::Modifiers::none());
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Selected row"), 0));
        cx.simulate_keystrokes("tab enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        gallery.read_with(cx, |g, _| assert_eq!(g.story.value("Selected row"), 1));
        assert_eq!(cx.debug_bounds("table-row-1"), Some(row));
    }

    #[gpui::test]
    fn wrapping_columns_leave_room_for_fixed_content_and_align_the_footer(cx: &mut TestAppContext) {
        use components::{TableColumn, Theme};
        struct Mixed;
        impl Render for Mixed {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Table::new(
                    "rules",
                    [TableColumn::flex("Intent", 1., px(100.)), "Priority".into()],
                )
                .row(
                    TableRow::new()
                        .id("errors")
                        .cell("Keep submitted values visible when the payment fails.")
                        .cell("Required"),
                )
                .footer(TableRow::new().id("count").cell("One rule").cell("1"))
                .render(Theme::dark())
            }
        }
        let (_, cx) = cx.add_window_view(|_, _| Mixed);
        let [wide, narrow] = [560., 218.].map(|width| {
            cx.simulate_resize(size(px(width), px(220.)));
            cx.run_until_parked();
            let header = cx.debug_bounds("table-header-rules-Priority").unwrap();
            let body = cx.debug_bounds("table-cell-errors-Priority").unwrap();
            let footer = cx.debug_bounds("table-cell-count-Priority").unwrap();
            assert_eq!(header.left(), body.left());
            assert_eq!(footer.left(), body.left());
            assert_eq!(body.right(), px(width));

            body.size
        });
        assert!(narrow.height > wide.height);
        assert_eq!(narrow.width, wide.width);
    }

    #[gpui::test]
    fn column_sizes_follow_content_across_rows(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(Gallery::new);
        cx.simulate_resize(size(px(1400.), px(900.)));
        gallery.update(cx, |gallery, cx| {
            gallery.story = StoryState::new(&STORY, 0);
            cx.notify();
        });
        cx.run_until_parked();

        let table = cx.debug_bounds("entities-table").unwrap();
        assert_eq!(table.size.width, px(672.));

        let entity = cx.debug_bounds("table-header-entities-Entity").unwrap();
        let kind = cx.debug_bounds("table-header-entities-Type").unwrap();
        let status = cx.debug_bounds("table-header-entities-Status").unwrap();
        let first = cx.debug_bounds("table-cell-1-Status").unwrap();
        let second = cx.debug_bounds("table-cell-2-Status").unwrap();
        assert!(entity.size.width > kind.size.width);
        assert_eq!(status.right(), table.right());
        assert_eq!(first.left(), status.left());
        assert_eq!(second.left(), status.left());
        assert_eq!(entity.size.height, px(29.));
        assert_eq!(second.top() - first.top(), px(32.));

        cx.simulate_resize(size(px(520.), px(900.)));
        cx.run_until_parked();
        let narrow = cx.debug_bounds("entities-table").unwrap();
        let last = cx.debug_bounds("table-cell-1-Status").unwrap();
        assert!(last.right() > narrow.right());
        assert_eq!(narrow.size.height, table.size.height);
    }
}
