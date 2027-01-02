use super::{MIN_TRANSCRIPT_HEIGHT, Mode};
use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, Div, Entity, EntityId, MouseButton, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, ResizeEdge, Size, Stateful, canvas, div, prelude::*, px, size,
};
use std::ops::Range;

pub(super) const MARGIN: f32 = 12.;

#[derive(Clone, Default, PartialEq)]
pub(super) struct Area {
    pub size: Size<Pixels>,
    pub document: Range<Pixels>,
}

#[derive(Default, Clone, Copy)]
struct Placement {
    origin: Option<Point<Pixels>>,
    width: Option<Pixels>,
    height: Option<Pixels>,
}

#[derive(Clone, Copy)]
struct Drag {
    pointer: Point<Pixels>,
    start: Bounds<Pixels>,
    edge: Option<ResizeEdge>,
    initial: Placement,
}

impl Drag {
    fn apply(
        self,
        position: Point<Pixels>,
        limit: Size<Pixels>,
        minimum: Pixels,
        place: &mut Placement,
    ) {
        use ResizeEdge::*;
        *place = self.initial;
        let delta = position - self.pointer;
        let mut start = self.start.origin;
        let mut end = self.start.bottom_right();
        let Some(edge) = self.edge else {
            let pad = px(MARGIN);
            start += delta;
            start.x = start
                .x
                .min(limit.width - self.start.size.width - pad)
                .max(pad);
            start.y = start
                .y
                .min(limit.height - self.start.size.height - pad)
                .max(pad);
            place.origin = Some(start);
            place.width = Some(self.start.size.width);
            return;
        };

        // Move only the grabbed edges, including when a size limit is reached.
        let min_width = px(260.).min(self.start.size.width);
        let min_height = minimum.min(self.start.size.height);
        let pad = px(MARGIN);
        match edge {
            Left | TopLeft | BottomLeft => {
                start.x = (start.x + delta.x).max(pad).min(end.x - min_width)
            }
            Right | TopRight | BottomRight => {
                end.x = (end.x + delta.x)
                    .min(limit.width - pad)
                    .max(start.x + min_width)
            }
            _ => {}
        }
        match edge {
            Top | TopLeft | TopRight => {
                start.y = (start.y + delta.y).max(pad).min(end.y - min_height)
            }
            Bottom | BottomLeft | BottomRight => {
                end.y = (end.y + delta.y)
                    .min(limit.height - pad)
                    .max(start.y + min_height)
            }
            _ => {}
        }
        place.origin = Some(start);
        if !matches!(edge, Top | Bottom) {
            place.width = Some(end.x - start.x);
        }
        if !matches!(edge, Left | Right) && delta.y != px(0.) {
            place.height = Some(end.y - start.y);
        } else if delta.x != px(0.) && self.start.size.height >= px(MIN_TRANSCRIPT_HEIGHT) {
            // Rewrapping the transcript must not move either horizontal edge.
            place.height.get_or_insert(self.start.size.height);
        }
    }
}

#[derive(Default)]
pub struct Sizing {
    popup: Placement,
    wide: Placement,
    measured: Bounds<Pixels>,
    inset: Pixels,
    drag: Option<Drag>,
}

impl Sizing {
    pub(super) fn inset(&self) -> f32 {
        self.inset.into()
    }

    pub(super) fn height(&self, mode: Mode) -> Option<Pixels> {
        match mode {
            Mode::Popup => self.popup.height,
            Mode::Wide => self.wide.height,
            _ => None,
        }
    }

    fn placement(&mut self, mode: Mode) -> &mut Placement {
        if mode == Mode::Wide {
            &mut self.wide
        } else {
            &mut self.popup
        }
    }
}

/// Geometry and local resizing state for a chat panel.
pub struct PanelLayout {
    pub(super) mode: Mode,
    pub(super) area: Area,
    pub(super) sizing: Entity<Sizing>,
    pub(super) review: bool,
    pub(super) owner: EntityId,
    pub(super) document_owner: Option<EntityId>,
}

impl PanelLayout {
    pub const POPUP_WIDTH: f32 = 492.;

    pub fn new(mode: Mode, size: Size<Pixels>, sizing: Entity<Sizing>, owner: EntityId) -> Self {
        Self {
            mode,
            area: Area {
                size,
                document: px(0.)..size.width,
            },
            sizing,
            review: false,
            owner,
            document_owner: None,
        }
    }

    pub fn width(&self, cx: &App) -> Pixels {
        let state = self.sizing.read(cx);
        let margin = px(MARGIN * 2.);
        let width = match self.mode {
            Mode::Tab => return self.area.size.width,
            Mode::Wide => state.wide.width.unwrap_or(px(840.)),
            Mode::Popup | Mode::Minimized => {
                let document = &self.area.document;
                let available = document.end - document.start - margin;
                let width = state
                    .popup
                    .width
                    .unwrap_or(available.min(px(Self::POPUP_WIDTH)));
                if self.mode == Mode::Minimized {
                    width.min(available)
                } else {
                    width
                }
            }
        };
        width.min(self.area.size.width - margin).max(px(0.))
    }

    fn handle(&self, id: &'static str, edge: Option<ResizeEdge>, cx: &App) -> Stateful<Div> {
        use ResizeEdge::*;
        let mode = self.mode;
        let sizing = self.sizing.clone();
        let chat = self.owner;
        let cursor = match edge {
            Some(TopLeft | BottomRight) => CursorStyle::ResizeUpLeftDownRight,
            Some(TopRight | BottomLeft) => CursorStyle::ResizeUpRightDownLeft,
            Some(Left | Right) => CursorStyle::ResizeLeftRight,
            Some(Top | Bottom) => CursorStyle::ResizeUpDown,
            None if sizing.read(cx).drag.is_some() => CursorStyle::ClosedHand,
            None => CursorStyle::OpenHand,
        };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .occlude()
            .cursor(cursor)
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                sizing.update(cx, |state, _| {
                    if edge.is_some() && event.click_count == 2 {
                        state.drag = None;
                        *state.placement(mode) = Placement::default();
                    } else {
                        state.drag = Some(Drag {
                            pointer: event.position,
                            start: state.measured,
                            edge,
                            initial: *state.placement(mode),
                        });
                    }
                });
                cx.notify(chat);
            })
    }

    pub(super) fn title_bar(&self, cx: &App) -> Stateful<Div> {
        self.handle("agent-title-bar", None, cx)
            .h_full()
            .flex_1()
            .min_w(px(28.))
    }

    pub(super) fn floating_window(
        &self,
        frame: Div,
        card: Stateful<Div>,
        height: Option<Pixels>,
        minimum: Pixels,
        cx: &App,
    ) -> Div {
        use ResizeEdge::*;
        let mode = self.mode;
        let area = self.area.size;
        let document = self.area.document.clone();
        let state = self.sizing.read(cx);
        let wide = mode == Mode::Wide;
        let placement = if wide { state.wide } else { state.popup };
        let margin = px(MARGIN);
        let available = size(
            (area.width - margin * 2.).max(px(0.)),
            (area.height - margin * 2.).max(px(0.)),
        );
        let width = self.width(cx);
        let default_x = if wide {
            (area.width - width) * 0.5
        } else if self.review {
            document.end - width - margin
        } else {
            (document.start + document.end - width) * 0.5
        };
        let x = placement.origin.map_or(default_x, |p| p.x);
        let left = (x - margin).clamp(px(0.), available.width - width);
        // Keep the title bar in place until the composer needs room to grow upward.
        let space = match placement.origin {
            Some(p) => div()
                .min_h_0()
                .h((p.y - margin).max(px(0.)))
                .flex_shrink_1(),
            None => div().min_h_0().flex_1(),
        };
        let card = card
            .flex_none()
            .ml(left)
            .w(width)
            .max_h(available.height)
            .when_some(height, |s, h| {
                if h < px(MIN_TRANSCRIPT_HEIGHT) && !wide {
                    s.min_h(h.min(available.height))
                } else {
                    s.h(h.min(available.height))
                }
            });
        let vertical = |id, side| {
            self.handle(id, Some(side), cx)
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(4.))
        };
        let horizontal = |id, side| {
            self.handle(id, Some(side), cx)
                .absolute()
                .left_0()
                .right_0()
                .h(px(4.))
        };
        let corner = |id, side| self.handle(id, Some(side), cx).absolute().size(px(12.));
        let card = card
            .child(vertical("agent-edge-left", Left).left_0())
            .child(vertical("agent-edge-right", Right).right_0())
            .child(horizontal("agent-edge-top", Top).top_0())
            .child(horizontal("agent-edge-bottom", Bottom).bottom_0())
            .child(corner("agent-resize-left", TopLeft).left_0().top_0())
            .child(corner("agent-resize-right", TopRight).right_0().top_0())
            .child(
                corner("agent-resize-bottom-left", BottomLeft)
                    .left_0()
                    .bottom_0(),
            )
            .child(
                corner("agent-resize-bottom-right", BottomRight)
                    .right_0()
                    .bottom_0(),
            );

        let measure = self.sizing.clone();
        let root = self.document_owner;
        let moving = self.sizing.clone();
        let chat = self.owner;
        frame
            .flex()
            .flex_col()
            .items_start()
            .p(margin)
            .on_children_prepainted(move |children, _, cx| {
                let [_, card, surface, ..] = children.as_slice() else {
                    return;
                };
                // Keep the popup position relative to its container.
                let bounds = Bounds::new(card.origin - surface.origin, card.size);
                let over_document = bounds.left() < document.end && bounds.right() > document.start;
                let inset = if over_document && area.height - bounds.bottom() < px(64.) {
                    area.height - bounds.top()
                } else {
                    px(0.)
                };
                let inset_changed = mode == Mode::Popup && measure.read(cx).inset != inset;
                if !inset_changed && measure.read(cx).measured == bounds {
                    return;
                }
                measure.update(cx, |state, _| {
                    state.measured = bounds;
                    if inset_changed {
                        state.inset = inset;
                    }
                });
                if inset_changed && let Some(root) = root {
                    cx.notify(root);
                }
            })
            .child(space)
            .child(card)
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let sizing = moving.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture
                                && event.dragging()
                                && let Some(drag) = sizing.read(cx).drag
                            {
                                sizing.update(cx, |state, _| {
                                    drag.apply(
                                        event.position,
                                        bounds.size,
                                        minimum,
                                        state.placement(mode),
                                    );
                                });
                                cx.notify(chat);
                                cx.stop_propagation();
                            }
                        });
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture
                                && event.button == MouseButton::Left
                                && moving.read(cx).drag.is_some()
                            {
                                moving.update(cx, |state, _| state.drag = None);
                                cx.notify(chat);
                                cx.stop_propagation();
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
    }
}
