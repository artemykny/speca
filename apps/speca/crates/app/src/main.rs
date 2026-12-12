use components::{Button, Icon, Theme};
use gpui::{
    Context, FontWeight, QuitMode, Role, TaskExt, TitlebarOptions, Window, WindowOptions, div,
    prelude::*, px,
};

#[derive(Default)]
struct Speca {
    count: u64,
}

impl Render for Speca {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::from_appearance(window.appearance());
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .font_family(components::FONT_FAMILY)
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(theme.muted_foreground)
                    .child("Count"),
            )
            .child(
                div()
                    .id("count")
                    .role(Role::Status)
                    .aria_label(format!("Count {}", self.count))
                    .text_size(px(48.))
                    .line_height(px(60.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .mb(px(16.))
                    .child(self.count.to_string()),
            )
            .child(
                Button::new("increment", "Increment")
                    .icon(Icon::Plus)
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.count += 1;
                        cx.notify();
                    }))
                    .render(theme),
            )
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            components::load_fonts(cx);
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Speca".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                window.on_next_frame(|window, cx| window.focus_next(cx));
                cx.new(|_| Speca::default())
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
