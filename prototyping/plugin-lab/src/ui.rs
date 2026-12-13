use crate::{LANGUAGES, Lab, Slot};
use gpui::{Context, FontWeight, Window, div, prelude::*, px, rgb};

const INK: u32 = 0x182b48;
const MUTED: u32 = 0x526681;
const LINE: u32 = 0xdbe3ee;
const BLUE: u32 = 0x2858c6;
const WHITE: u32 = 0xffffff;

fn button(
    label: &'static str,
    enabled: bool,
    primary: bool,
    cx: &Context<Lab>,
    action: impl Fn(&mut Lab, &mut Context<Lab>) + 'static,
) -> impl IntoElement {
    div()
        .id(label)
        .px(px(13.))
        .py(px(6.))
        .rounded(px(7.))
        .border_1()
        .font_weight(FontWeight::MEDIUM)
        .border_color(rgb(if primary { BLUE } else { LINE }))
        .bg(rgb(if primary { BLUE } else { WHITE }))
        .text_color(rgb(if primary { WHITE } else { INK }))
        .when(!enabled, |b| b.opacity(0.42))
        .when(enabled, |b| {
            b.cursor_pointer()
                .hover(move |style| style.bg(rgb(if primary { 0x214da8 } else { 0xeff4fc })))
                .on_click(cx.listener(move |lab, _, _, cx| action(lab, cx)))
        })
        .child(label)
}

impl Lab {
    fn toolbar(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(66.))
            .px(px(22.))
            .gap(px(8.))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(
                div()
                    .text_size(px(19.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Mounting plate"),
            )
            .child(
                div()
                    .rounded(px(5.))
                    .bg(rgb(0xe9effa))
                    .text_color(rgb(BLUE))
                    .text_size(px(12.))
                    .px(px(6.))
                    .py(px(2.))
                    .child(format!("v{}", self.doc.revision)),
            )
            .child(div().flex_1())
            .child(button(
                "Undo",
                !self.busy && self.doc.can_undo(),
                false,
                cx,
                |lab, cx| {
                    lab.doc.undo();
                    lab.publish("Host", "Undo", cx);
                },
            ))
            .child(button(
                "Reset",
                !self.busy && !self.doc.is_initial(),
                false,
                cx,
                |lab, cx| {
                    if lab.doc.reset().expect("initial plate is valid") {
                        lab.publish("Host", "Reset", cx);
                    }
                },
            ))
            .child(button(
                "Reload plugins",
                !self.busy && !self.loading(),
                true,
                cx,
                Lab::reload,
            ))
    }

    fn panel(&self, index: usize) -> impl IntoElement {
        let language = LANGUAGES[index];
        let (title, state, content) = match &self.slots[index] {
            Slot::Loading => (
                "Loading…".to_owned(),
                0xdda034,
                div()
                    .flex()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(MUTED))
                    .child("Starting WebAssembly…")
                    .into_any_element(),
            ),
            Slot::Failed(error) => (
                "Failed to load".to_owned(),
                0xc13e46,
                div()
                    .p(px(20.))
                    .text_color(rgb(0xad3036))
                    .child(error.clone())
                    .into_any_element(),
            ),
            Slot::Loaded(guest) => (
                guest.info.title.clone(),
                0x19a176,
                guest.surface.clone().into_any_element(),
            ),
        };
        div()
            .flex()
            .flex_col()
            .h_full()
            .min_w_0()
            .when(index == 0, |el| el.flex_1())
            .when(index == 1, |el| {
                el.flex_none()
                    .w(px(304.))
                    .border_l_1()
                    .border_color(rgb(LINE))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .gap(px(7.))
                    .px(px(20.))
                    .h(px(44.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(14.))
                            .child(title),
                    )
                    .child(div().flex_1())
                    .child(div().size(px(7.)).rounded_full().bg(rgb(state)))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(MUTED))
                            .child(language.name()),
                    ),
            )
            .child(div().flex_1().min_h_0().overflow_hidden().child(content))
    }

    fn console(&self, cx: &Context<Self>) -> impl IntoElement {
        let header = div()
            .flex()
            .gap(px(20.))
            .h(px(38.))
            .items_center()
            .flex_none()
            .children(
                ["Activity", "Operations"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, label)| {
                        let active = self.operations_open == (i == 1);
                        div()
                            .id(label)
                            .cursor_pointer()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if active { BLUE } else { MUTED }))
                            .hover(|style| style.text_color(rgb(BLUE)))
                            .on_click(cx.listener(move |lab, _, _, cx| {
                                lab.operations_open = i == 1;
                                cx.notify();
                            }))
                            .child(label)
                    }),
            );
        let body = div()
            .id("console")
            .overflow_y_scroll()
            .flex_1()
            .min_h_0()
            .text_size(px(12.));
        let body = if self.operations_open {
            body.flex()
                .flex_wrap()
                .gap(px(6.))
                .content_start()
                .children(self.slots.iter().enumerate().flat_map(|(index, slot)| {
                    let Slot::Loaded(guest) = slot else {
                        return vec![];
                    };
                    guest
                        .info
                        .operations
                        .iter()
                        .map(|op| {
                            let name = op.clone();
                            div()
                                .id(gpui::SharedString::from(format!("{index}-{op}")))
                                .cursor_pointer()
                                .rounded(px(5.))
                                .py(px(4.))
                                .px(px(8.))
                                .bg(rgb(if index == 0 { 0xe7eeff } else { 0xe3f6f1 }))
                                .hover(|style| style.bg(rgb(0xcfdff4)))
                                .on_click(cx.listener(move |lab, _, _, cx| {
                                    lab.operations_open = false;
                                    lab.enqueue(index, name.clone(), cx)
                                }))
                                .child(op.clone())
                        })
                        .collect()
                }))
        } else {
            body.children(self.log.iter().map(|line| {
                div()
                    .flex()
                    .h(px(23.))
                    .items_center()
                    .child(
                        div()
                            .w(px(48.))
                            .text_color(rgb(MUTED))
                            .child(format!("v{}", line.revision)),
                    )
                    .child(
                        div()
                            .w(px(98.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(line.source),
                    )
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_color(rgb(MUTED))
                            .child(line.message.clone()),
                    )
            }))
        };
        div()
            .h(px(122.))
            .flex_none()
            .flex()
            .flex_col()
            .border_t_1()
            .border_color(rgb(LINE))
            .px(px(22.))
            .pb(px(10.))
            .child(header)
            .child(body)
    }
}

impl Render for Lab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(WHITE))
            .text_color(rgb(INK))
            .text_size(px(13.))
            .child(self.toolbar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.panel(0))
                    .child(self.panel(1)),
            )
            .child(self.console(cx))
    }
}
