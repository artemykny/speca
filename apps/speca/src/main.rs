use gpui::{AppContext, EmptyView, QuitMode, TaskExt, TitlebarOptions, WindowOptions};

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Speca".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |_, cx| cx.new(|_| EmptyView))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}
