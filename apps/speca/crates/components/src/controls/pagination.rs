use super::Listener;
use crate::{Button, ButtonSize, ButtonVariant, Icon, Theme};
use gpui::{App, Div, ElementId, Role, Stateful, Window, div, prelude::*, px};
use std::rc::Rc;

pub struct Pagination {
    id: ElementId,
    page: usize,
    count: usize,
    compact: bool,
    on_select: Option<Rc<Listener<usize>>>,
}

fn visible_pages(page: usize, count: usize) -> Vec<usize> {
    if count <= 7 {
        return (1..=count).collect();
    }
    let start = page.saturating_sub(1).clamp(2, count - 3);
    vec![1, start, start + 1, start + 2, count]
}

impl Pagination {
    /// Pages are numbered from one.
    pub fn new(id: impl Into<ElementId>, page: usize, count: usize) -> Self {
        Self {
            id: id.into(),
            page: page.max(1).min(count),
            count,
            compact: false,
            on_select: None,
        }
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        let target = |button: Button, index: usize, disabled: bool| {
            let handler = self.on_select.clone();
            button
                .on_click(move |_, w, cx| {
                    if !disabled && let Some(h) = &handler {
                        h(&index, w, cx)
                    }
                })
                .render(t)
                .role(Role::Link)
        };
        let edge = |next: bool| {
            let (id, icon, label, disabled, page) = if next {
                (
                    "next",
                    Icon::ChevronRight,
                    "Next",
                    self.page >= self.count,
                    self.page.saturating_add(1),
                )
            } else {
                (
                    "previous",
                    Icon::ChevronLeft,
                    "Previous",
                    self.page <= 1,
                    self.page.saturating_sub(1),
                )
            };
            let button = Button::new(id, label)
                .variant(ButtonVariant::Ghost)
                .size(if self.compact {
                    ButtonSize::IconSmall
                } else {
                    ButtonSize::Small
                })
                .icon(icon);
            // Aria-disabled links remain focusable and keep their hover affordance.
            target(button, page, disabled)
                .when(disabled, |s| s.opacity(0.5))
                .when(next && !self.compact, |s| {
                    s.flex_row_reverse().pl(px(10.)).pr(px(8.))
                })
                .aria_label(format!("Go to {} page", label.to_lowercase()))
        };
        let mut group = div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label("Pagination")
            .flex()
            .items_center()
            .justify_center()
            .gap(px(2.))
            .child(edge(false));
        let mut last = 0;
        for i in visible_pages(self.page, self.count) {
            if i - last > 1 {
                group = group.child(
                    div()
                        .size(px(Theme::SMALL_CONTROL_HEIGHT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::More.render(14., t.muted_foreground)),
                );
            }
            let selected = i == self.page;
            let button = Button::new(i, i.to_string())
                .size(ButtonSize::Small)
                .variant(if selected {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                });
            group = group.child(
                target(button, i, false)
                    .aria_selected(selected)
                    .aria_label(format!("Page {i}"))
                    .px_0()
                    .min_w(px(Theme::SMALL_CONTROL_HEIGHT)),
            );
            last = i;
        }
        group.child(edge(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_current_page_and_both_limits() {
        assert!(visible_pages(0, 0).is_empty());
        for page in 1..=20 {
            let pages = visible_pages(page, 20);
            assert!(pages.contains(&page));
            assert_eq!(pages.first(), Some(&1));
            assert_eq!(pages.last(), Some(&20));
            assert!(pages.windows(2).all(|p| p[0] < p[1]));
        }
    }
}
