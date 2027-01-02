use super::{Choice, SizeMenu, Symbol, Theme, action};
use gpui::{
    Along, Anchor, App, Axis, Bounds, Context, Div, ElementId, Entity, Pixels, Size, Stateful,
    Window, anchored, deferred, div, point, prelude::*, px,
};

#[derive(Default)]
struct Menu {
    open: bool,
    bounds: Bounds<Pixels>,
}

impl Menu {
    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }
}

fn popup(
    id: &'static str,
    theme: Theme,
    trigger: Stateful<Div>,
    body: impl FnOnce(Entity<Menu>) -> Div,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = (ElementId::from("menu"), id);
    let menu = window.use_keyed_state(id.clone(), cx, |_, _| Menu::default());
    let Menu { open, bounds } = *menu.read(cx);
    let toggle = menu.clone();
    let anchor = menu.clone();
    let wrapper = div()
        .on_children_prepainted(move |children, window, cx| {
            anchor.update(cx, |state, _| {
                if let Some(&next) = children.first()
                    && state.bounds != next
                {
                    state.bounds = next;
                    if state.open {
                        window.on_next_frame(|window, _| window.refresh());
                    }
                }
            });
        })
        .id(id)
        .flex()
        .flex_none()
        .child(trigger.aria_expanded(open).on_click(move |_, _, cx| {
            toggle.update(cx, |state, cx| {
                state.open = !state.open;
                cx.notify();
            })
        }));
    if !open {
        return wrapper;
    }
    let pointer = menu.clone();
    let panel = body(menu.clone())
        .id("options")
        .flex()
        .flex_col()
        .p_1()
        .min_w(px(180.))
        .max_h(px(320.))
        .overflow_y_scroll()
        .rounded_md()
        .bg(theme.popover)
        .shadow(theme.popup_shadows())
        .occlude()
        .on_mouse_down_out(move |event, _, cx| {
            if !bounds.contains(&event.position) {
                pointer.update(cx, Menu::close);
            }
        });
    let position = anchored()
        .attach(bounds, Anchor::BottomLeft)
        .offset(point(px(0.), px(4.)));
    wrapper
        .child(deferred(position.child(panel)))
        .on_key_down(move |event, _, cx| {
            if event.keystroke.key == "escape" {
                menu.update(cx, Menu::close);
                cx.stop_propagation();
            }
        })
}

pub(super) fn select(t: Theme, choice: Choice, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let trigger = action("select", "Visual variant", t)
        .px_2()
        .py_1()
        .w_full()
        .gap_1()
        .bg(t.secondary)
        .child(
            div()
                .flex_1()
                .truncate()
                .child(choice.labels[choice.selected]),
        )
        .child(
            t.widgets
                .symbol(Symbol::ChevronDown, 12., t.muted_foreground),
        );
    let options = |menu: Entity<Menu>| {
        div().children(choice.labels.iter().enumerate().map(|(i, &label)| {
            let handler = choice.select.clone();
            let menu = menu.clone();
            action(("case", i), label, t)
                .debug_selector(move || format!("case-{label}"))
                .px_2()
                .py_1()
                .aria_selected(choice.selected == i)
                .when(choice.selected == i, |s| s.bg(t.accent))
                .child(label)
                .on_click(move |_, window, cx| {
                    menu.update(cx, Menu::close);
                    handler(&i, window, cx);
                })
        }))
    };
    popup(choice.id, t, trigger, options, window, cx)
}

pub(super) fn size_menu(
    t: Theme,
    trigger: Stateful<Div>,
    menu: SizeMenu,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let field = |axis, label: &'static str| {
        let value = menu
            .requested
            .along(axis)
            .unwrap_or(menu.available.along(axis))
            .round();
        let step = |name, sign, delta: f32| {
            let resize = menu.resize.clone();
            action(name, name, t)
                .debug_selector(move || name.into())
                .size(px(28.))
                .justify_center()
                .child(sign)
                .on_click(move |event, window, cx| {
                    let step = if event.modifiers().shift { 10. } else { 1. };
                    let next = (value + px(delta * step)).max(px(1.));
                    resize(
                        &menu.requested.apply_along(axis, |_| Some(next)),
                        window,
                        cx,
                    );
                })
        };
        let (less, more) = if axis == Axis::Horizontal {
            ("Decrease width", "Increase width")
        } else {
            ("Decrease height", "Increase height")
        };
        div()
            .flex()
            .items_center()
            .child(div().w(px(60.)).child(label))
            .child(step(less, "−", -1.))
            .child(div().w(px(72.)).text_center().child(format!("{value}")))
            .child(step(more, "+", 1.))
    };
    let reset = menu.resize.clone();
    let body = |_| {
        div()
            .gap_1()
            .text_size(px(13.))
            .child(field(Axis::Horizontal, "Width"))
            .child(field(Axis::Vertical, "Height"))
            .child(
                action("reset-size", "Reset preview size", t)
                    .debug_selector(|| "reset-size".into())
                    .justify_center()
                    .py_1()
                    .child("Reset")
                    .on_click(move |_, window, cx| reset(&Size::default(), window, cx)),
            )
    };
    popup("preview-size", t, trigger, body, window, cx)
}
