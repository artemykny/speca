use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Chart, ChartSeries, Icon};
use gpui::{AnyElement, Context, Window, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Chart",
    Icon::ChartBar,
    "Hover over a day to inspect the number of changes.",
    render,
)
.controls(&[Control::Toggle("Compare", false)])
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let mut chart = Chart::new("weekly", ["Mon", "Tue", "Wed", "Thu", "Fri"])
        .series(ChartSeries::new("Changes", [8., 12., 6., 15., 10.]));
    if gallery.story.enabled("Compare") {
        chart = chart
            .series(ChartSeries::new("Reviews", [6., 9., 8., 12., 7.]))
            .legend(true);
    }
    chart
        .render(t)
        .aria_label("Changes by day")
        .w(px(512.))
        .max_w_full()
        .h(px(256.))
        .max_h_full()
        .into_any_element()
}
