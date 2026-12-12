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
    1,
)])
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let mut table =
        Table::new("entities", ["Entity", "Type", "Status"]).caption("Workspace entities");
    for (i, (name, kind, status, variant)) in [
        (
            "Workspace navigation",
            "Specification",
            "Approved",
            BadgeVariant::Default,
        ),
        (
            "Branch switcher",
            "Component",
            "Needs review",
            BadgeVariant::Outline,
        ),
        (
            "Entity tree",
            "Component",
            "In progress",
            BadgeVariant::Secondary,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        table = table.row(
            TableRow::new()
                .selected(i == gallery.story.value("Selected row"))
                .cell(div().font_weight(FontWeight::MEDIUM).child(name))
                .cell(kind)
                // Match the inline badge's baseline inside the text line.
                .cell(Badge::new(status).variant(variant).render(t).mt(px(1.))),
        );
    }
    table
        .render(t)
        .w_full()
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
        assert!((table.size.height - px(189.5)).abs() <= px(0.5));
        let entity = cx.debug_bounds("table-cell-0-0").unwrap();
        let kind = cx.debug_bounds("table-cell-0-1").unwrap();
        let status = cx.debug_bounds("table-cell-0-2").unwrap();
        let first = cx.debug_bounds("table-cell-1-2").unwrap();
        let second = cx.debug_bounds("table-cell-2-2").unwrap();
        assert!(entity.size.width > kind.size.width);
        assert_eq!(status.right(), table.right());
        assert_eq!(first.left(), status.left());
        assert_eq!(second.left(), status.left());
        assert_eq!(second.top() - first.top(), px(38.));

        cx.simulate_resize(size(px(520.), px(900.)));
        cx.run_until_parked();
        let narrow = cx.debug_bounds("entities-table").unwrap();
        let last = cx.debug_bounds("table-cell-1-2").unwrap();
        assert!(last.right() > narrow.right());
        assert_eq!(narrow.size.height, table.size.height);
    }
}
