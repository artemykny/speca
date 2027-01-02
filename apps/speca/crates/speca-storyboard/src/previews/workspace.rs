use super::{
    Host, agentic_chat,
    entity_view::{PAYMENT, PAYMENT_FEATURE},
    left_sidebar, review, right_sidebar, window_layout,
};
use app::views::{
    Activity,
    window_layout::{TabBar, WindowLayout},
};
use components::Icon;
use gpui::{AnyElement, Context, Window, div, prelude::*};

pub fn entity<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let layout = window_layout::payment_window(host.theme(), window, cx, true, false);
    screen(host, layout, window, cx)
}

pub fn changes<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let tabs = TabBar {
        entries: vec![
            (PAYMENT.into(), Icon::FileText, false),
            (PAYMENT_FEATURE.into(), Icon::FileText, false),
            ("Propagation".into(), Icon::Branch, false),
        ],
        selected: Some(2),
        read_only_branch: None,
    };
    let mut layout = WindowLayout::new(review::changes_panel(t, window, cx), tabs);
    layout.sidebar = Some((
        Activity::Changes,
        left_sidebar::changes_panel(t, window, cx),
    ));
    layout.supports_inspector = false;
    layout.can_go_back = true;
    screen(host, layout, window, cx)
}

pub fn review<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let tabs = TabBar {
        entries: vec![
            (PAYMENT.into(), Icon::FileText, false),
            (format!("Review · {PAYMENT}").into(), Icon::GitDiff, false),
            (PAYMENT_FEATURE.into(), Icon::FileText, false),
        ],
        selected: Some(1),
        read_only_branch: None,
    };
    let mut layout = WindowLayout::new(review::review_panel(t, window, cx), tabs);
    layout.sidebar = Some((Activity::Changes, left_sidebar::review_panel(t, window, cx)));
    layout.inspector = Some(right_sidebar::review_inspector(t, window, cx));
    layout.can_go_back = true;
    screen(host, layout, window, cx)
}

fn screen<H: Host>(
    host: &H,
    mut layout: WindowLayout,
    window: &mut Window,
    cx: &mut Context<H>,
) -> AnyElement {
    layout.document = div()
        .relative()
        .size_full()
        .child(layout.document)
        .child(agentic_chat::minimized(host.theme(), window, cx))
        .into_any_element();
    window_layout::preview(host, layout, cx)
}
