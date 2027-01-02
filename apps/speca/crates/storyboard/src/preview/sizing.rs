use super::{Gallery, action};
use crate::{Catalog, SizeMenu, Symbol};
use gpui::{Context, Div, FontWeight, Pixels, Size, Stateful, Window, prelude::*, px};
use std::rc::Rc;

fn dimension(value: Pixels) -> String {
    format!("{:.0}", f32::from(value))
}

impl<C: Catalog> Gallery<C> {
    pub(super) fn size_menu(
        &self,
        compact: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let custom = self.preview_size != Size::default();
        let trigger = action("size-menu", "Preview size", t)
            .debug_selector(|| "preview-size".into())
            .gap(px(6.))
            .h(px(30.))
            .px_2()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .when(custom, |s| s.bg(t.accent))
            .child(if custom && !compact {
                let size = self
                    .preview_size
                    .map(|v| v.map_or_else(|| "Auto".to_owned(), dimension));
                format!("{} × {}", size.width, size.height)
            } else {
                "Size".to_owned()
            })
            .child(
                t.widgets
                    .symbol(Symbol::ChevronDown, 12., t.muted_foreground),
            );
        t.widgets.size_menu(
            t,
            trigger,
            SizeMenu {
                requested: self.preview_size,
                available: self.preview_scroll.bounds().size,
                align_start: self.review.is_some(),
                resize: Rc::new(cx.listener(|g, size: &Size<Option<Pixels>>, _, cx| {
                    g.preview_size = *size;
                    cx.notify();
                })),
            },
            window,
            cx,
        )
    }
}
