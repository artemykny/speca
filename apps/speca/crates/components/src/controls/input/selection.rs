//! Collect the displayed text of a document, including nested controls and custom
//! views. Hit testing uses the exact layouts that GPUI shaped for this frame.
use super::editor::Editor;
use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, Pixels, Point, SharedString, StyledText, TextLayout, Window, fill, point, prelude::*,
    px, size,
};
use std::{cell::RefCell, ops::Range, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;

struct Run {
    field: SharedString,
    layout: TextLayout,
    clip: Bounds<Pixels>,
    editor: Option<Entity<Editor>>,
}

#[derive(Clone, Default)]
pub struct TextMap(Rc<RefCell<Vec<Run>>>);

#[derive(Clone, Default)]
struct Scope {
    map: TextMap,
    field: SharedString,
}

thread_local! {
    static CURRENT: RefCell<Option<Scope>> = const { RefCell::new(None) };
}

// Scope construction to the document body. Other panes (and another Storyboard
// preview in the same window) never share the map.
fn scoped<T>(scope: Scope, build: impl FnOnce() -> T) -> T {
    struct Restore(Option<Scope>);
    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.set(self.0.take());
        }
    }
    let _restore = Restore(CURRENT.replace(Some(scope)));
    build()
}

pub fn field<T>(label: impl Into<SharedString>, build: impl FnOnce() -> T) -> T {
    let Some(mut scope) = CURRENT.with_borrow(Clone::clone) else {
        return build();
    };
    scope.field = label.into();
    scoped(scope, build)
}

pub fn text(value: impl Into<SharedString>) -> AnyElement {
    let value = value.into();
    if CURRENT.with_borrow(Option::is_none) {
        return value.into_any_element();
    }
    styled(StyledText::new(value))
}

pub fn styled(text: StyledText) -> AnyElement {
    track(text, None)
}

pub(super) fn track(text: StyledText, editor: Option<Entity<Editor>>) -> AnyElement {
    match CURRENT.with_borrow(Clone::clone) {
        Some(scope) => Fragment {
            text,
            scope,
            editor,
        }
        .into_any_element(),
        None => text.into_any_element(),
    }
}

// Register at paint time. A custom view can build text for a collapsed region
// without ever laying it out, and GPUI cannot hit-test an unmeasured layout.
struct Fragment {
    text: StyledText,
    scope: Scope,
    editor: Option<Entity<Editor>>,
}

impl Element for Fragment {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.text.request_layout(id, inspector, window, cx)
    }
    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text.prepaint(id, inspector, bounds, state, window, cx)
    }
    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text
            .paint(id, inspector, bounds, state, prepaint, window, cx);
        self.scope.map.0.borrow_mut().push(Run {
            field: self.scope.field.clone(),
            layout: self.text.layout().clone(),
            clip: window.content_mask().bounds,
            editor: self.editor.take(),
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Endpoint(usize, usize);

#[derive(Clone)]
pub struct TextRange {
    start: Endpoint,
    end: Endpoint,
    pub field: SharedString,
    pub quote: String,
    pub offset: usize,
    pub position: Point<Pixels>,
}

impl Run {
    fn text(&self) -> String {
        let mut text = self.layout.text();
        if self.editor.is_some() && text.ends_with('\u{200b}') {
            text.pop();
        }
        text
    }
}

impl TextMap {
    pub fn collect<T>(build: impl FnOnce() -> T) -> (Self, T) {
        let scope = Scope::default();
        (scope.map.clone(), scoped(scope, build))
    }

    pub fn hit(&self, at: Point<Pixels>) -> Option<Endpoint> {
        self.0
            .borrow()
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, run)| {
                if !run.clip.contains(&at) || !run.layout.bounds().contains(&at) {
                    return None;
                }
                let byte = run.layout.index_for_position(at).unwrap_or_else(|i| i);
                Some(Endpoint(i, byte.min(run.layout.len())))
            })
    }

    pub fn in_editor(&self, from: Endpoint) -> bool {
        self.0
            .borrow()
            .get(from.0)
            .is_some_and(|run| run.editor.is_some())
    }

    pub fn drag(&self, from: Endpoint, at: Point<Pixels>, clicks: usize) -> Option<TextRange> {
        let to = self.hit(at).or_else(|| {
            let runs = self.0.borrow();
            let run = runs.get(from.0)?;
            let index = run.layout.index_for_position(at).unwrap_or_else(|i| i);
            Some(Endpoint(from.0, index.min(run.layout.len())))
        })?;
        self.range(from, to, clicks)
    }

    pub fn editor_selection(&self, window: &Window, cx: &App) -> Option<TextRange> {
        let (i, range) = self.0.borrow().iter().enumerate().find_map(|(i, run)| {
            let editor = run.editor.as_ref()?.read(cx);
            let range = editor.selection();
            (editor.focus.is_focused(window) && !range.is_empty()).then_some((i, range))
        })?;
        self.range(Endpoint(i, range.start), Endpoint(i, range.end), 1)
    }

    fn range(&self, from: Endpoint, to: Endpoint, clicks: usize) -> Option<TextRange> {
        let runs = self.0.borrow();
        let (mut start, mut end) = (from.min(to), from.max(to));
        let first = runs.get(start.0)?;
        let last = runs.get(end.0)?;
        if clicks > 1 && start == end {
            let text = first.text();
            let word = text
                .split_word_bound_indices()
                .find(|(i, s)| clicks == 2 && start.1 < i + s.len())
                .map_or(0..text.len(), |(i, s)| i..i + s.len());
            start.1 = word.start;
            end.1 = word.end;
        }
        if start == end {
            return None;
        }
        let mut quote = String::new();
        let mut previous = None;
        for (i, run) in runs.iter().enumerate().take(end.0 + 1).skip(start.0) {
            let text = run.text();
            let a = if i == start.0 { start.1 } else { 0 };
            let b = if i == end.0 {
                end.1.min(text.len())
            } else {
                text.len()
            };
            let line = run.layout.bounds().top();
            if let Some(y) = previous
                && y != line
            {
                quote.push('\n');
            }
            quote.push_str(text.get(a..b)?);
            previous = Some(line);
        }
        let field = first.field.clone();
        let offset = runs[..start.0]
            .iter()
            .filter(|r| r.field == first.field)
            .map(|r| r.text().len())
            .sum::<usize>()
            + start.1;
        let head = first.layout.position_for_index(start.1)?;
        let tail = last.layout.position_for_index(end.1)?;
        let position = if head.y == tail.y {
            point((head.x + tail.x) / 2., head.y)
        } else {
            head
        };
        (!quote.trim().is_empty()).then_some(TextRange {
            start,
            end,
            field,
            quote,
            offset,
            position,
        })
    }

    /// Match the exact quote within its field. The offset distinguishes repeated
    /// words and lets the highlight follow a passage after an edit before it.
    pub fn marks<'a>(
        &self,
        comments: impl Iterator<Item = (usize, &'a str, usize, &'a str)>,
    ) -> Vec<(usize, Bounds<Pixels>)> {
        let runs = self.0.borrow();
        let mut text = String::new();
        let mut spans = Vec::new();
        let mut offsets = std::collections::HashMap::new();
        for (i, run) in runs.iter().enumerate() {
            if i > 0 && runs[i - 1].layout.bounds().top() != run.layout.bounds().top() {
                text.push('\n');
            }
            let offset = offsets.entry(&run.field).or_insert(0_usize);
            let start = text.len();
            text.push_str(&run.text());
            spans.push((start..text.len(), *offset));
            *offset += text.len() - start;
        }
        let mut marks = Vec::new();
        for (id, field, offset, quote) in comments {
            let start = text
                .match_indices(quote)
                .filter_map(|(at, _)| {
                    let i = spans.partition_point(|(span, _)| span.end <= at);
                    let (span, base) = spans.get(i)?;
                    if runs[i].field != field || !span.contains(&at) {
                        return None;
                    }
                    Some(((base + at - span.start).abs_diff(offset), at, i))
                })
                .min();
            let Some((_, start, first)) = start else {
                continue;
            };
            let end = start + quote.len();
            for (i, (span, _)) in spans.iter().enumerate().skip(first) {
                if span.start >= end {
                    break;
                }
                let run = &runs[i];
                let range = start.saturating_sub(span.start)..end.min(span.end) - span.start;
                for_bounds(&run.layout, range, |bounds| {
                    let visible = bounds.intersect(&run.clip);
                    if !visible.is_empty() {
                        marks.push((id, visible));
                    }
                });
            }
        }
        marks
    }

    pub fn paint(&self, selected: &TextRange, color: Hsla, window: &mut Window, cx: &App) {
        let runs = self.0.borrow();
        let start = selected.start;
        let end = selected.end;
        for (i, run) in runs.iter().enumerate().take(end.0 + 1).skip(start.0) {
            if run
                .editor
                .as_ref()
                .is_some_and(|e| e.read(cx).focus.is_focused(window))
            {
                continue;
            }
            let a = if i == start.0 { start.1 } else { 0 };
            let b = if i == end.0 { end.1 } else { run.layout.len() };
            for_bounds(&run.layout, a..b, |bounds| {
                let visible = bounds.intersect(&run.clip);
                if !visible.is_empty() {
                    window.paint_quad(fill(visible, color));
                }
            });
        }
    }
}

fn for_bounds(layout: &TextLayout, range: Range<usize>, mut paint: impl FnMut(Bounds<Pixels>)) {
    if range.is_empty() || range.end > layout.len() {
        return;
    }
    let Some(mut from) = layout.position_for_index(range.start) else {
        return;
    };
    let Some(to) = layout.position_for_index(range.end) else {
        return;
    };
    let height = layout.line_height();
    while from.y <= to.y && height > px(0.) {
        let right = if from.y < to.y {
            layout.bounds().right()
        } else {
            to.x
        };
        if right > from.x {
            paint(Bounds::new(from, size(right - from.x, height)));
        }
        from = point(layout.bounds().left(), from.y + height);
    }
}
