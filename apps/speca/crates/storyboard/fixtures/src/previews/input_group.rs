use super::Host;
use super::input;
use components::{
    Button, ButtonSize, ButtonVariant, Icon, Input, InputGroup, InputSize, Label, UiText,
};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

fn submit<H: Host>(host: &mut H, query: &str, cx: &mut Context<H>) {
    let query = query.trim();
    let result = if query.is_empty() {
        "Enter a search term.".to_owned()
    } else {
        format!("Searching for “{query}”.")
    };
    host.log(result.clone());
    host.state::<String>(cx)
        .update(cx, |text, _| *text = result);
    cx.notify();
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let focus = input::focus(window, cx);
    let theme = host.theme();
    let query = input::value(host, cx);
    let editor = Input::new("query", query.clone())
        .size([InputSize::Default, InputSize::Small][host.value("Size")])
        .focus_handle(&focus)
        .placeholder("Navigation")
        .on_change(input::change(cx))
        .on_submit(cx.listener(|host, text: &String, _, cx| submit(host, text, cx)));
    let button = Button::new("submit", "Search")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(move |host, _, _, cx| submit(host, &query, cx)))
        .render(theme)
        .text_color(theme.muted_foreground)
        .mr(px(-4.));
    let result = host.state::<String>(cx).read(cx).clone();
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
        .when(!result.is_empty(), |s| {
            s.child(
                div()
                    .meta_text()
                    .text_color(theme.muted_foreground)
                    .child(result),
            )
        })
        .into_any_element()
}
