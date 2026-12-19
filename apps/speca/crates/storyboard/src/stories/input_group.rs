use super::input;
use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{
    Button, ButtonSize, ButtonVariant, Icon, Input, InputGroup, InputSize, Label, UiText,
};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

pub(super) const STORY: Story = Story::component(
    "Input group",
    Icon::Search,
    "Combine text entry with an icon and a search action.",
    render,
)
.controls(&[Control::Choice("Size", &["Default", "Small"], 0)]);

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
        .size([InputSize::Default, InputSize::Small][gallery.story.value("Size")])
        .focus_handle(&focus)
        .placeholder("Navigation")
        .on_change(input::change(cx))
        .on_submit(cx.listener(|gallery, text: &String, _, cx| submit(gallery, text, cx)));
    let button = Button::new("submit", "Search")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(move |gallery, _, _, cx| submit(gallery, &query, cx)))
        .render(theme)
        .text_color(theme.muted_foreground)
        .mr(px(-4.));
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn clicking_the_search_icon_focuses_the_editor(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input group");
    let group = cx.debug_bounds("search-group").unwrap();
    let icon = gpui::point(group.left() + px(17.), group.center().y);
    cx.simulate_click(icon, gpui::Modifiers::none());
    cx.simulate_input("Draft");
    cx.simulate_keystrokes("enter");
    gallery.read_with(cx, |g, _| {
        assert_eq!(g.story.actions.front().unwrap(), "Searching for “Draft”.");
    });
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn input_group_follows_the_editor_size(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = crate::tests::focus_story(cx, "Input group");
    gallery.update(cx, |g, cx| {
        g.story.set("Size", 1);
        cx.notify();
    });
    cx.run_until_parked();
    let group = cx.debug_bounds("search-group").unwrap();
    assert_eq!(
        group.size.height,
        px(components::Theme::SMALL_CONTROL_HEIGHT)
    );
}
