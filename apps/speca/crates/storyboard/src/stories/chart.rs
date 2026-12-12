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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn missing_values_reserve_space_without_showing_empty_readouts(cx: &mut gpui::TestAppContext) {
    struct SparseChart;
    impl Render for SparseChart {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Chart::new("weekly", ["Mon", "Tue", "Wed", "Thu"])
                .series(ChartSeries::new("Changes", [5., f32::NAN, 4.]))
                .series(ChartSeries::new("Reviews", [2., 3.]))
                .render(components::Theme::dark())
                .w(px(410.))
                .h(px(210.))
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| SparseChart);
    let plot = cx.debug_bounds("chart-plot").unwrap();
    let first = cx.debug_bounds("chart-bar-0-0").unwrap();
    let second = cx.debug_bounds("chart-bar-1-1").unwrap();
    let third = cx.debug_bounds("chart-bar-2-0").unwrap();
    assert_eq!(second.size.width, first.size.width);
    assert_eq!(third.left(), first.left() + plot.size.width / 2.);
    assert!(cx.debug_bounds("chart-bar-1-0").is_none());
    let hover = |cx: &mut gpui::VisualTestContext, x| {
        cx.simulate_mouse_move(
            gpui::point(plot.left() + px(x), plot.center().y),
            None,
            gpui::Modifiers::none(),
        );
        cx.debug_bounds("chart-readout")
    };
    assert_eq!(hover(cx, 150.).unwrap().size.height, px(46.));
    assert!(hover(cx, 350.).is_none());
}
