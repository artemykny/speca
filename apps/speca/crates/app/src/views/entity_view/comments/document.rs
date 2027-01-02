use super::{
    Comment, Name, Phase, Picking, Selection, Target, WorkspaceScreen, available, begin, composer,
    picking, popup_placement, tint,
};
use components::{
    Button, Icon, Theme,
    selection::{TextMap, TextRange},
};
use gpui::{
    Anchor, AnyElement, Bounds, Context, DispatchPhase, Div, Entity, MouseButton, MouseMoveEvent,
    Pixels, Point, Stateful, Window, anchored, canvas, deferred, div, fill, point, prelude::*, px,
};

pub(crate) fn document(
    g: &WorkspaceScreen,
    path: Name,
    review: bool,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
    build: impl FnOnce(&mut Window, &mut Context<WorkspaceScreen>) -> AnyElement,
) -> AnyElement {
    let name = g.sidebar.catalog.key(path);
    if !available(g, name, cx) {
        return build(window, cx);
    }
    let inline = g.session().navigation.read(cx).live_propagation();
    let state = picking(g, name, cx);
    let r = g.session().inspector.read(cx).refreshes.get(name);
    let revision = r
        .filter(|r| review && matches!(r.phase, Phase::Review | Phase::Approved))
        .map(|r| r.revisions.len() + 1);
    let key = if review {
        "review-selection"
    } else {
        "entity-selection"
    };
    let annotations: Vec<_> = r
        .into_iter()
        .flat_map(|r| &r.feedback)
        .filter_map(|entry| {
            let selection = entry.comment.selection.as_ref()?;
            (selection.revision == revision).then(|| (entry.id, selection.clone()))
        })
        .collect();
    let (map, body) = TextMap::collect(|| build(window, cx));
    let selected = state.read(cx).range.clone();
    let mut surface = if inline {
        div()
            .id(("propagation-selection".into(), name))
            .debug_selector(move || format!("propagation-selection-{name}"))
            .w_full()
            .flex_none()
            .min_w_0()
    } else {
        div()
            .id(key)
            .size_full()
            .overflow_hidden()
            .debug_selector(move || key.into())
    }
    .relative()
    .child(body)
    .child(highlights(
        state.clone(),
        map.clone(),
        annotations,
        inline,
        g.theme,
    ));
    if let Some(range) = &selected {
        surface = surface.child(highlight(map.clone(), range.clone(), g.theme));
    }
    if let Some(draft) = state.read(cx).draft.clone() {
        let bounds = state.read(cx).bounds;
        let popup = composer(g, name, &draft, window, cx);
        let button = state.read(cx).button;
        let (width, offset) = popup_placement(bounds, button, super::EDITOR_WIDTH);
        let position = selected.as_ref().map(|r| r.position).or_else(|| {
            let id = draft.editing?;
            state
                .read(cx)
                .marks
                .iter()
                .find(|m| m.0 == id)
                .map(|m| m.1.top_center())
        });
        let anchor = if position.is_none() && !button.is_empty() {
            anchored()
                .attach(button, Anchor::BottomLeft)
                .anchor(Anchor::TopLeft)
                .offset(point(offset, px(4.)))
                .snap_to_window_with_margin(px(8.))
        } else {
            let at = position.unwrap_or_else(|| bounds.center());
            let x =
                (at.x - width / 2.).clamp(bounds.left() + px(8.), bounds.right() - width - px(8.));
            let (y, anchor) = if position.is_none() {
                (at.y, Anchor::LeftCenter)
            } else if at.y > bounds.center().y {
                (at.y - px(7.), Anchor::BottomLeft)
            } else {
                (at.y + px(27.), Anchor::TopLeft)
            };
            anchored().position(point(x, y)).anchor(anchor)
        };
        let popup = anchor.child(popup.w(width));
        return surface
            .child(deferred(popup).with_priority(2))
            .into_any_element();
    }
    surface = select(surface, &state, map, name, cx);
    if let Some(range) = selected {
        let scroll = state.clone();
        surface = surface.on_scroll(move |_, window, cx| {
            scroll.update(cx, |s, _| {
                s.down = None;
                s.range = None;
            });
            window.refresh();
        });
        if state.read(cx).down.is_none() {
            let at = range.position;
            let target = Selection {
                field: range.field.to_string(),
                quote: range.quote,
                offset: range.offset,
                revision,
            };
            surface = surface.child(trigger(g, name, at, Target::New(Some(target)), cx));
        }
    } else if let Some((id, bounds)) = state.read(cx).hover {
        surface = surface.child(trigger(g, name, bounds.top_center(), Target::Edit(id), cx));
    }
    surface.into_any_element()
}

fn select(
    mut surface: Stateful<Div>,
    state: &Entity<Picking>,
    map: TextMap,
    name: Name,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let down = state.clone();
    let hits = map.clone();
    surface = surface.capture_any_mouse_down(move |event, window, cx| {
        if event.button != MouseButton::Left {
            return;
        }
        down.update(cx, |s, _| {
            s.down = hits.hit(event.position).map(|p| (p, event.click_count));
            if s.range.take().is_some() {
                window.refresh();
            }
        });
    });
    let moving = state.clone();
    let hits = map.clone();
    surface = surface.on_mouse_move(move |event, window, cx| {
        if event.pressed_button == Some(MouseButton::Left)
            && let Some((from, _)) = moving.read(cx).down
        {
            moving.update(cx, |s, _| s.range = hits.drag(from, event.position, 1));
            window.refresh();
        }
    });
    let view = cx.entity();
    let up = state.clone();
    let hits = map.clone();
    surface = surface.capture_any_mouse_up(move |event, window, cx| {
        if event.button != MouseButton::Left {
            return;
        }
        let Some((from, clicks)) = up.read(cx).down else {
            return;
        };
        if clicks == 1
            && hits.hit(event.position) == Some(from)
            && let Some(&(id, _)) = up
                .read(cx)
                .marks
                .iter()
                .rev()
                .find(|(_, bounds)| bounds.contains(&event.position))
        {
            // Let a text editor finish its click before the popup takes focus.
            if !hits.in_editor(from) {
                cx.stop_propagation();
            }
            let view = view.clone();
            window.defer(cx, move |window, cx| {
                view.update(cx, |g, cx| begin(g, name, Target::Edit(id), window, cx));
            });
            return;
        }
        let latest = hits.drag(from, event.position, clicks).or_else(|| {
            hits.in_editor(from)
                .then(|| hits.editor_selection(window, cx))
                .flatten()
        });
        // A text drag on a link or table row must not activate it on release.
        if latest.is_some() && !hits.in_editor(from) {
            cx.stop_propagation();
        }
        up.update(cx, |s, _| {
            s.down = None;
            s.range = latest;
        });
        window.refresh();
    });
    // A drag that ends in another proposal cannot select text across both.
    let outside = state.clone();
    surface = surface.on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
        if outside.read(cx).down.is_some() {
            outside.update(cx, |s, _| {
                s.down = None;
                s.range = None;
            });
            window.refresh();
        }
    });
    let keys = state.clone();
    let hits = map.clone();
    surface = surface.capture_key_down(move |event, window, cx| {
        let key = &event.keystroke;
        let selecting = key.modifiers.shift
            || key.key == "a" && (key.modifiers.platform || key.modifiers.control);
        if !selecting && keys.read(cx).range.is_none() {
            return;
        }
        let keys = keys.clone();
        let hits = hits.clone();
        // Let the focused editor update its selection before we read the new range.
        window.defer(cx, move |window, cx| {
            let range = selecting
                .then(|| hits.editor_selection(window, cx))
                .flatten();
            keys.update(cx, |s, _| s.range = range);
            window.refresh();
        });
    });
    surface
}

/// Display saved passage comments without installing selection or editing handlers.
pub fn highlighted(comments: &[Comment], theme: Theme, build: impl FnOnce() -> Div) -> Div {
    let (map, body) = TextMap::collect(build);
    let annotations = comments
        .iter()
        .enumerate()
        .filter_map(|(id, note)| Some((id, note.selection.clone()?)))
        .collect::<Vec<_>>();
    body.relative().child(
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                paint_marks(&map, &annotations, None, theme, window);
            },
        )
        .absolute()
        .inset_0()
        .size_full(),
    )
}

fn paint_marks(
    map: &TextMap,
    annotations: &[(usize, Selection)],
    hover: Option<usize>,
    theme: Theme,
    window: &mut Window,
) -> Vec<(usize, Bounds<Pixels>)> {
    if annotations.is_empty() {
        return Vec::new();
    }
    let marks = map.marks(annotations.iter().map(|(id, selection)| {
        (
            *id,
            selection.field.as_str(),
            selection.offset,
            selection.quote.as_str(),
        )
    }));
    for &(id, bounds) in &marks {
        let opacity = if hover == Some(id) { 0.42 } else { 0.26 };
        window.paint_quad(fill(bounds, tint(theme).opacity(opacity)));
    }
    marks
}

fn highlights(
    paint: Entity<Picking>,
    map: TextMap,
    annotations: Vec<(usize, Selection)>,
    inline: bool,
    theme: Theme,
) -> impl IntoElement {
    let measure = paint.clone();
    canvas(
        move |bounds, window, cx| {
            // An iteration row can be much taller or shorter than the visible document.
            let bounds = if inline {
                window.content_mask().bounds
            } else {
                bounds
            };
            measure.update(cx, |s, _| s.bounds = bounds);
        },
        move |_, _, window, cx| {
            let hover = paint.read(cx).hover.map(|(id, _)| id);
            let marks = paint_marks(&map, &annotations, hover, theme, window);
            paint.update(cx, |s, _| {
                if s.hover.is_some_and(|h| !marks.contains(&h)) {
                    s.hover = None;
                }
                s.marks = marks;
            });
            if !annotations.is_empty() {
                watch_hover(paint, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

fn watch_hover(state: Entity<Picking>, window: &mut Window) {
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase != DispatchPhase::Capture || event.pressed_button.is_some() {
            return;
        }
        let s = state.read(cx);
        if s.range.is_some() || s.draft.is_some() {
            return;
        }
        let p = event.position;
        // Keep the action reachable across the gap above its passage.
        if let Some((_, bounds)) = s.hover {
            let at = bounds.top_center();
            if p.y <= at.y && p.y >= at.y - px(36.) && (p.x - at.x).abs() <= px(16.) {
                return;
            }
        }
        let hover = s
            .marks
            .iter()
            .rev()
            .copied()
            .find(|(_, bounds)| bounds.contains(&p));
        if hover != s.hover {
            state.update(cx, |s, _| s.hover = hover);
            window.refresh();
        }
    });
}

fn trigger(
    g: &WorkspaceScreen,
    name: Name,
    at: Point<Pixels>,
    target: Target,
    cx: &Context<WorkspaceScreen>,
) -> impl IntoElement + use<> {
    let t = g.theme;
    let (id, label) = match target {
        Target::New(_) => ("comment-selection", "Comment on selection"),
        Target::Edit(_) => ("comment-hover", "Edit comment"),
    };
    let button = Button::icon_action(
        id,
        label,
        Icon::ChatCircle.render(17., t.primary_foreground),
    )
    .hover_bg(t.primary.opacity(0.9))
    .on_click(cx.listener(move |g, _, window, cx| begin(g, name, target.clone(), window, cx)))
    .render(t)
    .debug_selector(move || id.into())
    .occlude()
    .bg(t.primary)
    .shadow(t.popup_shadows())
    .on_mouse_down_out(cx.listener(move |g, _, window, cx| {
        picking(g, name, cx).update(cx, |s, _| {
            s.range = None;
            s.hover = None;
        });
        window.refresh();
    }));
    deferred(
        anchored()
            .position(at)
            .anchor(Anchor::BottomCenter)
            .offset(point(px(0.), px(-5.)))
            .snap_to_window_with_margin(px(6.))
            .child(button),
    )
    // Keep passage actions below an open comments popover.
    .with_priority(1)
}

fn highlight(map: TextMap, range: TextRange, theme: Theme) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, _, window, cx| {
            map.paint(&range, theme.blue().opacity(0.23), window, cx);
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
