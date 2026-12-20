#![cfg(debug_assertions)]

use components::{
    Alert, Avatar, Bubble, Button, Chart, ChartSeries, Combobox, DropdownMenu, Icon, MenuItem,
    Message, NativeSelect, Select, Table, TableColumn, TableRow, Theme,
};
use gpui::{Context, Modifiers, TestAppContext, Window, div, prelude::*, px, size};

#[gpui::test]
fn wide_actions_leave_room_for_the_description(cx: &mut TestAppContext) {
    struct WithAction;
    impl Render for WithAction {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let t = Theme::light();
            Alert::new("ready", "Ready for review")
                .description("Your draft contains three updated files.")
                .icon(Icon::Info)
                .action(
                    Button::new("review", "Review changes")
                        .render(t)
                        .debug_selector(|| "review".into()),
                )
                .render(t)
                .w(px(395.))
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| WithAction);
    let body = cx.debug_bounds("alert-body").unwrap();
    let action = cx.debug_bounds("review").unwrap();
    assert!(body.right() < action.left());
}

#[gpui::test]
fn missing_values_reserve_space_without_showing_empty_readouts(cx: &mut TestAppContext) {
    struct SparseChart;
    impl Render for SparseChart {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Chart::new("weekly", ["Mon", "Tue", "Wed", "Thu"])
                .series(ChartSeries::new("Changes", [5., f32::NAN, 4.]))
                .series(ChartSeries::new("Reviews", [2., 3.]))
                .render(Theme::dark())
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
            Modifiers::none(),
        );
        cx.debug_bounds("chart-readout")
    };
    assert_eq!(hover(cx, 150.).unwrap().size.height, px(46.));
    assert!(hover(cx, 350.).is_none());
}

#[gpui::test]
fn a_footer_keeps_the_top_avatar_aligned_with_the_header(cx: &mut TestAppContext) {
    struct WithFooter;
    impl Render for WithFooter {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::light();
            Message::new()
                .avatar(
                    Avatar::new("AL")
                        .render(theme)
                        .debug_selector(|| "avatar".into()),
                )
                .avatar_at_top(true)
                .header(div().debug_selector(|| "sender".into()).child("Alex Lee"))
                .bubble(Bubble::new("Ready for review"))
                .footer("10:30")
                .render(theme)
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| WithFooter);
    let avatar = cx.debug_bounds("avatar").unwrap();
    let sender = cx.debug_bounds("sender").unwrap();
    assert_eq!(avatar.top(), sender.top());
}

#[gpui::test]
fn keyboard_scrolls_to_an_offscreen_submenu(cx: &mut TestAppContext) {
    struct LongMenu(Theme);
    impl Render for LongMenu {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let trigger = Button::new("trigger", "Actions")
                .popup_trigger()
                .render(self.0)
                .debug_selector(|| "trigger".into());
            let mut rows = (0..12)
                .map(|i| MenuItem::new(i, format!("Action {i}")))
                .collect::<Vec<_>>();
            rows.push(MenuItem::submenu(
                "Show",
                [MenuItem::new(12, "All changes")],
            ));
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(DropdownMenu::new("actions", trigger, rows).render(self.0, w, cx))
        }
    }

    for theme in [Theme::light(), Theme::dark()] {
        let (_, cx) = cx.add_window_view(|_, _| LongMenu(theme));
        cx.simulate_resize(size(px(820.), px(320.)));
        cx.run_until_parked();
        let trigger = cx.debug_bounds("trigger").unwrap();
        cx.simulate_click(trigger.center(), Modifiers::none());
        cx.simulate_keystrokes("end");
        let popup = cx.debug_bounds("menu-0").unwrap();
        let row = cx.debug_bounds("menu-0-row-12").unwrap();
        assert_eq!(popup.top(), trigger.bottom() + px(4.));
        assert!(row.bottom() <= popup.bottom());
        cx.simulate_keystrokes("right");
        let child = cx.debug_bounds("menu-1").unwrap();
        assert!(child.top() <= row.center().y && child.bottom() >= row.center().y);
        cx.simulate_keystrokes("left home");
        assert!(cx.debug_bounds("menu-0-row-0").unwrap().top() >= popup.top());
    }
}

#[gpui::test]
fn long_lists_keep_the_trigger_and_selected_option_visible(cx: &mut TestAppContext) {
    struct Pickers(Theme);
    impl Render for Pickers {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let items = || (0..10).map(|i| format!("Option {i}"));
            let select = Select::new("basic", items())
                .selected(9)
                .render(self.0, w, cx);
            let native = NativeSelect::new("native", items())
                .selected(9)
                .render(self.0, w, cx);
            let combo = Combobox::new("combo", items())
                .selected(9)
                .render(self.0, w, cx);
            div()
                .size_full()
                .flex()
                .items_center()
                .gap_4()
                .child(select.w(px(200.)).debug_selector(|| "basic".into()))
                .child(native.w(px(200.)).debug_selector(|| "native".into()))
                .child(combo.w(px(200.)).debug_selector(|| "combo".into()))
        }
    }

    for theme in [Theme::light(), Theme::dark()] {
        let (_, cx) = cx.add_window_view(|_, _| Pickers(theme));
        cx.simulate_resize(size(px(820.), px(320.)));
        cx.run_until_parked();
        for (name, gap) in [("basic", 4.), ("native", 4.), ("combo", 6.)] {
            let trigger = cx.debug_bounds(name).unwrap();
            cx.simulate_click(trigger.center(), Modifiers::none());
            let popup = cx.debug_bounds("picker-popup").unwrap();
            assert_eq!(popup.top(), trigger.bottom() + px(gap));
            assert!(popup.bottom() <= px(320.));
            assert!(cx.debug_bounds("picker-option-9").unwrap().bottom() <= popup.bottom());
            if name != "combo" {
                cx.simulate_keystrokes("home escape enter");
                assert!(cx.debug_bounds("picker-option-9").unwrap().bottom() <= popup.bottom());
            }
            cx.simulate_keystrokes("escape");
        }
    }
}

#[gpui::test]
fn wrapping_columns_leave_room_for_fixed_content_and_align_the_footer(cx: &mut TestAppContext) {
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
