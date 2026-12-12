use components::{
    Icon, Sidebar, SidebarCollapse, SidebarGroup, SidebarItem, SidebarSide, SidebarVariant,
};
use gpui::{AnyElement, Context, FontWeight, Window, div, prelude::*, px};

use crate::{
    Gallery,
    catalog::{Control, Story},
};

const PAGES: &[&str] = &["Changes", "Files", "Reviews"];

pub(super) const STORY: Story = Story::component(
    "Sidebar",
    Icon::PanelLeft,
    "Choose a workspace view and toggle the sidebar with its button or ⌘/Ctrl+B.",
    render,
)
.controls(&[
    Control::Choice("Variant", &["Sidebar", "Floating", "Inset"], 0),
    Control::Choice("Collapse", &["Icons", "Offscreen", "None"], 0),
    Control::Choice("Side", &["Left", "Right"], 0),
    Control::Toggle("Collapsed", false),
]);

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let page = gallery.story.value("Page");
    let icons = [Icon::FileText, Icon::Folder, Icon::CheckCircle];
    let items = PAGES
        .iter()
        .enumerate()
        .map(|(index, &name)| SidebarItem::new(index, name, icons[index]).active(page == index));
    let sidebar = Sidebar::new("example", gallery.story.enabled("Collapsed"))
        .variant(
            [
                SidebarVariant::Default,
                SidebarVariant::Floating,
                SidebarVariant::Inset,
            ][gallery.story.value("Variant")],
        )
        .collapsible(
            [
                SidebarCollapse::Icon,
                SidebarCollapse::Offcanvas,
                SidebarCollapse::None,
            ][gallery.story.value("Collapse")],
        )
        .side(if gallery.story.enabled("Side") {
            SidebarSide::Right
        } else {
            SidebarSide::Left
        })
        .header(
            div()
                .px_2()
                .py_1()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Speca"),
        )
        .group(SidebarGroup::new("Workspace", items))
        .footer(
            div()
                .px_2()
                .py_1()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(t.muted_foreground)
                .child("Design system example"),
        )
        .content(
            PAGES[page],
            div()
                .p_6()
                .text_color(t.muted_foreground)
                .child(format!("Viewing {}.", PAGES[page].to_lowercase())),
        )
        .on_toggle(cx.listener(|gallery, collapsed: &bool, _, cx| {
            gallery.story.set("Collapsed", usize::from(*collapsed));
            gallery
                .story
                .log(if *collapsed { "Collapsed" } else { "Expanded" });
            cx.notify();
        }))
        .on_select(cx.listener(|gallery, index: &usize, _, cx| {
            gallery.story.set("Page", *index);
            gallery.story.log(format!("Selected {}", PAGES[*index]));
            cx.notify();
        }))
        .render(t, window, cx);
    sidebar.into_any_element()
}
