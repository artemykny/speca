use super::*;

struct Notifications(ToastKind);

impl Render for Notifications {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let toaster = Toaster::new("notifications", window, cx);
        let sender = toaster.clone();
        let kind = self.0;
        div()
            .size_full()
            .child(
                Button::new("show", "Show")
                    .on_click(move |_, _, cx| {
                        sender.add(
                            Toast::new("Status").kind(kind).description("Draft ready"),
                            cx,
                        );
                    })
                    .render(Theme::light())
                    .debug_selector(|| "show-toast".into()),
            )
            .child(toaster.render(Theme::light(), window, cx))
    }
}

#[gpui::test]
fn notifications_expand_on_hover_and_expire(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Notifications(ToastKind::Success));
    cx.run_until_parked();
    let trigger = cx.debug_bounds("show-toast").unwrap();
    for _ in 0..2 {
        cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    }
    let top = cx.debug_bounds("toast-0").unwrap();
    assert_eq!(top.size, gpui::size(gpui::px(384.), gpui::px(63.)));
    assert!(cx.debug_bounds("toast-1").unwrap().bottom() > top.top());
    cx.simulate_mouse_move(top.center(), None, gpui::Modifiers::none());
    assert!(cx.debug_bounds("toast-1").unwrap().bottom() < top.top());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toast-1").is_some());
    cx.simulate_mouse_move(trigger.center(), None, gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toast-0").is_none());
}

#[gpui::test]
fn loading_notification_waits_for_dismissal(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Notifications(ToastKind::Loading));
    cx.run_until_parked();
    let trigger = cx.debug_bounds("show-toast").unwrap();
    cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    cx.run_until_parked();
    let card = cx.debug_bounds("toast-0").unwrap();
    let close = gpui::point(card.right() - gpui::px(30.), card.center().y);
    cx.simulate_click(close, gpui::Modifiers::none());
    assert!(cx.debug_bounds("toast-0").is_none());
}

#[gpui::test]
fn keyboard_focus_pauses_the_timeout(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Notifications(ToastKind::Info));
    let trigger = cx.debug_bounds("show-toast").unwrap();
    cx.simulate_click(trigger.center(), gpui::Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toast-0").is_some());
    cx.update(|window, cx| window.focus_prev(cx));
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(2));
    cx.run_until_parked();
    assert!(cx.debug_bounds("toast-0").is_none());
}
