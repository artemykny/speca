use super::Host;
use super::input;
use components::{Button, ButtonSize, ButtonVariant, Icon, Input, InputGroup, InputSize, Label};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    let theme = host.theme();
    let query = input::value(host, cx);
    let editor = Input::new("query", query)
        .size([InputSize::Default, InputSize::Small][host.value("Size")])
        .focus_handle(&focus)
        .placeholder("Navigation")
        .on_change(input::change(cx))
        .on_submit(cx.listener(|host, text: &String, _, cx| {
            host.log(format!("Submitted “{text}”"));
            cx.notify();
        }));
    let button = Button::new("submit", "Search")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(move |host, _, _, cx| {
            host.log("Clicked Search");
            cx.notify();
        }))
        .render(theme)
        .text_color(theme.muted_foreground)
        .mr(px(-4.));
    div()
        .w(px(384.).min(window.viewport_size().width * 0.85))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Label::new("Search changes")
                .for_control(&focus)
                .render(theme),
        )
        .child(
            InputGroup::new("search-group", editor)
                .inline_start(Icon::Search.render(16., theme.muted_foreground))
                .inline_end(button)
                .render(theme, window, cx)
                .debug_selector(|| "search-group".into())
                .aria_label("Search changes"),
        )
        .into_any_element()
}
