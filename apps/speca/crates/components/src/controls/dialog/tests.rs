use super::*;
use crate::{AlertDialog, Input, control_focus};
use gpui::{Context, Modifiers, TestAppContext};

#[derive(Default)]
struct Modal {
    alert: bool,
    open: bool,
    result: Option<DialogAction>,
}

impl Render for Modal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::light();
        let trigger = Button::new("open", "Open")
            .popup_trigger()
            .on_click(cx.listener(|owner, _, _, cx| {
                owner.open = true;
                cx.notify();
            }))
            .render(t)
            .debug_selector(|| "open-dialog".into());
        div().size_full().child(trigger).when(self.open, |s| {
            let dialog = Dialog::new("dialog", "Confirm")
                .cancel("Cancel")
                .confirm("OK")
                .on_action(cx.listener(|owner, action, _, cx| {
                    owner.open = false;
                    owner.result = Some(*action);
                    cx.notify();
                }));
            if self.alert {
                return s.child(AlertDialog::new(dialog).render(t, window, cx));
            }
            let focus = control_focus("field", window, cx);
            let input = Input::new("input", "")
                .focus_handle(&focus)
                .render(t, window, cx);
            s.child(
                dialog
                    .body(input)
                    .confirm_on_enter(&focus)
                    .render(t, window, cx),
            )
        })
    }
}

#[gpui::test]
fn an_alert_ignores_the_backdrop_and_returns_focus_on_escape(cx: &mut TestAppContext) {
    let (modal, cx) = cx.add_window_view(|_, _| Modal {
        alert: true,
        ..Default::default()
    });
    let trigger = cx.debug_bounds("open-dialog").unwrap();
    cx.simulate_click(trigger.center(), Modifiers::none());
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.simulate_click(point(px(80.), px(90.)), Modifiers::none());
    assert!(cx.debug_bounds("dialog-panel").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("dialog-panel").is_none());
    modal.read_with(cx, |m, _| {
        assert!(matches!(m.result, Some(DialogAction::Cancel)))
    });
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    cx.update(|window, cx| window.simulate_next_frame(cx));
    assert!(cx.debug_bounds("dialog-panel").is_some());
}

#[gpui::test]
fn a_modal_focuses_its_input_and_confirms_on_enter(cx: &mut TestAppContext) {
    let (modal, cx) = cx.add_window_view(|_, _| Modal::default());
    let trigger = cx.debug_bounds("open-dialog").unwrap();
    cx.simulate_click(trigger.center(), Modifiers::none());
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.simulate_keystrokes("enter");
    modal.read_with(cx, |m, _| {
        assert!(matches!(m.result, Some(DialogAction::Confirm)))
    });
    assert!(cx.debug_bounds("dialog-panel").is_none());
}
