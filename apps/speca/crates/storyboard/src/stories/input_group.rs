use super::input;
use crate::{Gallery, catalog::Story};
use components::{Button, ButtonSize, ButtonVariant, Icon, Input, InputGroup, Label, Theme};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Input group",
    Icon::Search,
    "Combine text entry with an icon and a search action.",
    render,
);

fn submit(gallery: &mut Gallery, query: &str, cx: &mut Context<Gallery>) {
    let query = query.trim();
    let result = if query.is_empty() {
        "Enter a search term.".to_owned()
    } else {
        format!("Searching for “{query}”.")
    };
    gallery.story.log(result.clone());
    gallery
        .story
        .state::<String>(cx)
        .update(cx, |text, _| *text = result);
    cx.notify();
}

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let focus = input::focus(window, cx);
    let theme = gallery.theme;
    let query = input::value(gallery, cx);
    let editor = Input::new("query", query.clone())
        .focus_handle(&focus)
        .placeholder("Navigation")
        .on_change(input::change(cx))
        .on_submit(cx.listener(|gallery, text: &String, _, cx| submit(gallery, text, cx)));
    let button = Button::new("submit", "Search")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(move |gallery, _, _, cx| submit(gallery, &query, cx)))
        .render(theme)
        .text_size(px(14.))
        .text_color(theme.muted_foreground)
        .line_height(px(20.))
        .px(px(6.))
        .rounded(px(Theme::RADIUS_XL))
        .mr(px(-4.8));
    let result = gallery.story.state::<String>(cx).read(cx).clone();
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
        .child(
            div()
                .text_color(theme.muted_foreground)
                .when(!result.is_empty(), |s| s.child(result)),
        )
        .into_any_element()
}
