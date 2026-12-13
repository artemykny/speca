mod overlay;
mod snapshot;

use crate::{Gallery, preview::tool, sidebar::action};
use components::{Icon, Spinner, Tabs, Theme};
use gpui::{Context, Div, FontWeight, Stateful, Task, Window, div, prelude::*, px};
use snapshot::{Baseline, Comparison, Settings};
use std::time::Duration;

pub(super) struct Review {
    images: Option<Result<Comparison, String>>,
    view: usize,
    split: f32,
    dragging: bool,
    _watch: Task<()>,
}

fn button(label: &'static str, icon: Icon, t: Theme) -> Stateful<Div> {
    action(label, label, t)
        .h(px(30.))
        .px_2()
        .gap(px(6.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .child(icon.render(16., t.muted_foreground))
        .child(label)
        .debug_selector(move || label.to_owned())
}

impl Gallery {
    pub fn preview_changed(&mut self) {
        self.picked = None;
        if let Some(review) = &mut self.review {
            review.images = None;
            review.dragging = false;
        }
    }

    pub fn review_tools(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_none()
            .gap_1()
            .child(
                button("Select", Icon::Button, self.theme)
                    .aria_label("Select component")
                    .on_click(cx.listener(|g, _, window, cx| g.start_picking(window, cx))),
            )
            .child(
                button("Compare", Icon::GitDiff, self.theme)
                    .on_click(cx.listener(|g, _, window, cx| g.compare(window, cx))),
            )
    }

    fn compare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picked = None;
        let watch = cx.spawn(async move |this, cx| {
            let mut last = None;
            let mut baseline = None;
            while let Ok(Some((settings, pending))) = this.update_in(cx, |g, window, _| {
                let review = g.review.as_ref()?;
                Some((Settings::new(g, window), review.images.is_none()))
            }) {
                let (head, modified) = cx.background_spawn(async { snapshot::revision() }).await;
                let key = (settings, head, modified);
                if pending || last.as_ref() != Some(&key) {
                    let _ = this.update(cx, |gallery, cx| {
                        if let Some(review) = &mut gallery.review {
                            review.images = None;
                            cx.notify();
                        }
                    });
                    let settings = key.0.clone();
                    let head = key.1.clone();
                    let (next, result) = cx
                        .background_spawn(async move {
                            let result = Baseline::get(&mut baseline, head)
                                .and_then(|source| settings.compare(source));
                            (baseline, result)
                        })
                        .await;
                    baseline = next;
                    let _ = this.update_in(cx, |gallery, window, cx| {
                        if key.0 == Settings::new(gallery, window)
                            && let Some(review) = &mut gallery.review
                        {
                            review.images = Some(result.map_err(|error| format!("{error:#}")));
                            cx.notify();
                        }
                    });
                    last = Some(key);
                }
                cx.background_executor()
                    .timer(Duration::from_millis(800))
                    .await;
            }
        });
        let (view, split) = self.review.as_ref().map_or((1, 0.5), |r| (r.view, r.split));
        self.review = Some(Review {
            images: None,
            view,
            split,
            dragging: false,
            _watch: watch,
        });
        window.focus(&self.focus, cx);
        cx.notify();
    }
}

impl Review {
    pub fn toolbar(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        let bar = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .text_size(px(13.));
        let bar = match &self.images {
            None => bar
                .child(Spinner::new().render(t))
                .child("Rendering HEAD and the working tree…"),
            Some(Err(_)) => bar.child("Comparison unavailable"),
            Some(Ok(images)) if images.before.is_none() => {
                bar.child(format!("New since {} · Working tree", images.commit))
            }
            Some(Ok(images)) => {
                let tabs = Tabs::new("comparison", &["Before", "Split", "After"], self.view)
                    .on_select(cx.listener(|g, index: &usize, _, cx| {
                        if let Some(review) = &mut g.review {
                            review.view = *index;
                            cx.notify();
                        }
                    }))
                    .render(t);
                bar.child(tabs).child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(t.muted_foreground)
                        .child(if images.identical {
                            format!("No visual changes since {}", images.commit)
                        } else {
                            format!("{} → Working tree", images.commit)
                        }),
                )
            }
        };
        bar.child(div().flex_1())
            .child(
                tool("Refresh comparison", Icon::ArrowClockwise, t, false)
                    .on_click(cx.listener(|g, _, w, cx| g.compare(w, cx))),
            )
            .child(
                tool("Close comparison", Icon::Close, t, false).on_click(cx.listener(
                    |g, _, w, cx| {
                        g.review = None;
                        w.focus(&g.focus, cx);
                        cx.notify();
                    },
                )),
            )
    }
}
