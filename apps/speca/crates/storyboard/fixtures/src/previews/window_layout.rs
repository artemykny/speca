use super::{
    Host,
    entity_view::{self, PAYMENT, PAYMENT_FEATURE},
    left_sidebar, placeholder, right_sidebar,
};
use app::views::{
    Activity,
    window_layout::{self, Resize, TabBar, WindowLayout},
};
use components::{Icon, Theme};
use gpui::{AnyElement, App, Context, Window, container_query, div, prelude::*};

pub fn activity_bar<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let selected = (host.case() == 0).then_some(Activity::Workspace);
    div()
        .flex()
        .size_full()
        .child(window_layout::activity_bar(
            selected,
            host.theme(),
            window,
            cx,
        ))
        .into_any_element()
}

fn payment_tabs(unsaved: bool) -> TabBar {
    TabBar {
        entries: vec![
            (PAYMENT.into(), Icon::FileText, unsaved),
            (PAYMENT_FEATURE.into(), Icon::FileText, false),
            ("Receipt".into(), Icon::FileText, false),
        ],
        selected: Some(0),
        read_only_branch: None,
    }
}

pub fn tab_bar<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let tabs = match host.case() {
        2 => TabBar {
            read_only_branch: Some("delivery-estimates".into()),
            ..payment_tabs(false)
        },
        3 => TabBar::default(),
        case => payment_tabs(case == 1),
    };
    tabs.render(host.theme(), window, cx).into_any_element()
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let layout = payment_window(host.theme(), window, cx, host.case() == 0, host.structure());
    preview(host, layout, cx)
}

pub(super) fn payment_window(
    t: Theme,
    window: &mut Window,
    cx: &mut App,
    open: bool,
    structure: bool,
) -> WindowLayout {
    type Content = fn(Theme, &mut Window, &mut App) -> AnyElement;
    let mut slot = |label, icon, content: Content| {
        if structure {
            placeholder(label, icon, t).size_full().into_any_element()
        } else {
            content(t, window, cx)
        }
    };
    let document = slot("Document", Icon::FileText, entity_view::payment_form);
    let mut layout = WindowLayout::new(document, payment_tabs(false));
    if open {
        layout.sidebar = Some((
            Activity::Workspace,
            slot("Left sidebar", Icon::Folder, left_sidebar::workspace_panel),
        ));
        layout.inspector = Some(slot("Inspector", Icon::Info, right_sidebar::inspector));
    }
    layout
}

#[derive(Default)]
struct Widths {
    left: Option<f32>,
    right: Option<f32>,
}

pub(super) fn preview<H: Host>(
    host: &H,
    mut layout: WindowLayout,
    cx: &mut Context<H>,
) -> AnyElement {
    let t = host.theme();
    let widths = host.state::<Widths>(cx);
    layout.left_width = widths.read(cx).left;
    layout.right_width = widths.read(cx).right;
    let resize = cx.listener(move |_, resize: &Resize, _, cx| {
        widths.update(cx, |widths, _| match *resize {
            Resize::Left(width) => widths.left = Some(width),
            Resize::Right(width) => widths.right = Some(width),
        });
        cx.notify();
    });
    container_query(move |size, window, cx| {
        layout.render(size.width.into(), t, resize, window, cx).0
    })
    .into_any_element()
}
