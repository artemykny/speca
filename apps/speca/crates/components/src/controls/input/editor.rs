use std::ops::Range;

use gpui::{
    Bounds, ClipboardItem, Context, EntityInputHandler, FocusHandle, KeyDownEvent, Pixels, Point,
    ScrollHandle, TextLayout, UTF16Selection, Window, px, size,
};
use unicode_segmentation::UnicodeSegmentation;

use super::super::Listener;
use super::ReplaceListener;

struct Replacement {
    replaced: Option<Range<usize>>,
    inserted: Range<usize>,
}

#[derive(Default)]
struct Buffer {
    text: String,
    anchor: usize,
    cursor: usize,
    marked: Option<Range<usize>>,
}

impl Buffer {
    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    fn set_selection(&mut self, range: Range<usize>) {
        self.anchor = range.start;
        self.cursor = range.end;
    }

    fn select_digit(&mut self, index: usize, limit: usize) {
        let start = index.min(self.text.len()).min(limit.saturating_sub(1));
        self.set_selection(start..(start + 1).min(self.text.len()));
    }

    // GPUI's platform text input protocol counts UTF-16 code units. TextLayout uses bytes.
    fn byte(&self, utf16: usize) -> usize {
        let mut units = 0;
        for (index, ch) in self.text.char_indices() {
            if units >= utf16 {
                return index;
            }
            units += ch.len_utf16();
        }
        self.text.len()
    }

    fn bytes(&self, range: Range<usize>) -> Range<usize> {
        self.byte(range.start)..self.byte(range.end)
    }

    fn utf16(&self, range: Range<usize>) -> Range<usize> {
        let start = self.text[..range.start].encode_utf16().count();
        start..start + self.text[range].encode_utf16().count()
    }

    fn adjacent(&self, forward: bool) -> usize {
        if forward {
            self.text
                .grapheme_indices(true)
                .find(|(i, _)| *i > self.cursor)
                .map_or(self.text.len(), |(i, _)| i)
        } else {
            self.text
                .grapheme_indices(true)
                .rev()
                .find(|(i, _)| *i < self.cursor)
                .map_or(0, |(i, _)| i)
        }
    }

    fn word_edge(&self, forward: bool) -> usize {
        let mut words = self.text.unicode_word_indices();
        if forward {
            words
                .map(|(i, word)| i + word.len())
                .find(|end| *end > self.cursor)
                .unwrap_or(self.text.len())
        } else {
            words.rfind(|(i, _)| *i < self.cursor).map_or(0, |(i, _)| i)
        }
    }

    fn replace(&mut self, range: Option<Range<usize>>, text: &str, mode: Mode) -> Replacement {
        let range = range
            .map(|r| self.bytes(r))
            .or(self.marked.take())
            .unwrap_or_else(|| self.selection());
        let replacement = match mode {
            Mode::Digits(limit) => text
                .chars()
                .filter(char::is_ascii_digit)
                .take(limit.saturating_sub(self.text.len() - range.len()))
                .collect(),
            Mode::Single => text.replace("\r\n", " ").replace(['\r', '\n'], " "),
            Mode::Multi => text.replace("\r\n", "\n").replace('\r', "\n"),
        };
        // Reject non-digits without deleting a selected slot.
        if !text.is_empty() && replacement.is_empty() {
            return Replacement {
                replaced: None,
                inserted: self.cursor..self.cursor,
            };
        }
        let inserted = range.start..range.start + replacement.len();
        // Replacing a digit with itself still advances the selection.
        let changed = self.text[range.clone()] != replacement;
        if changed {
            self.text.replace_range(range.clone(), &replacement);
        }
        if let Mode::Digits(limit) = mode {
            // A filled slot is always selected for replacement. Only an empty
            // trailing slot has a collapsed caret.
            let index = if inserted.is_empty() && inserted.end < self.text.len() {
                inserted.end.saturating_sub(1)
            } else {
                inserted.end
            };
            self.select_digit(index, limit);
        } else {
            self.set_selection(inserted.end..inserted.end);
        }
        Replacement {
            replaced: changed.then_some(range),
            inserted,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Mode {
    Single,
    Multi,
    Digits(usize),
}

pub(crate) struct Editor {
    buffer: Buffer,
    pub focus: FocusHandle,
    focused: bool,
    pub mode: Mode,
    pub layout: Option<TextLayout>,
    pub selecting: bool,
    pub reveal_caret: bool,
    pub scroll: ScrollHandle,
    pub on_replace: Option<Box<ReplaceListener>>,
    pub on_change: Option<Box<Listener<String>>>,
    pub on_submit: Option<Box<Listener<String>>>,
}

impl Editor {
    pub fn new(focus: FocusHandle, mode: Mode) -> Self {
        Self {
            focus,
            focused: false,
            mode,
            scroll: ScrollHandle::new(),
            buffer: Buffer::default(),
            layout: None,
            selecting: false,
            reveal_caret: true,
            on_replace: None,
            on_change: None,
            on_submit: None,
        }
    }

    pub fn sync(
        &mut self,
        value: &str,
        cursor: Option<usize>,
        disabled: bool,
        select_on_focus: bool,
        window: &Window,
    ) {
        if self.buffer.text != value {
            let cursor = value.floor_char_boundary(cursor.unwrap_or(value.len()));
            self.buffer = Buffer {
                text: value.to_owned(),
                cursor,
                anchor: cursor,
                marked: None,
            };
            if let Mode::Digits(limit) = self.mode {
                self.buffer.select_digit(value.len(), limit);
            }
            self.layout = None;
            self.reveal_caret = true;
        }
        let focused = !disabled && self.focus.is_focused(window);
        if focused
            && !self.focused
            && self.mode == Mode::Single
            && (select_on_focus || window.last_input_was_keyboard())
        {
            self.buffer.set_selection(0..value.len());
        }
        self.focused = focused;
    }

    pub fn selection(&self) -> Range<usize> {
        self.buffer.selection()
    }

    pub fn marked(&self) -> Option<Range<usize>> {
        self.buffer.marked.clone()
    }

    pub fn cursor(&self) -> usize {
        self.buffer.cursor
    }

    fn index_at(&self, position: Point<Pixels>) -> usize {
        self.layout.as_ref().map_or(0, |layout| {
            let index = layout.index_for_position(position).unwrap_or_else(|i| i);
            self.buffer
                .text
                .floor_char_boundary(index.min(self.buffer.text.len()))
        })
    }

    fn line_edge(&self, end: bool) -> usize {
        let cursor = self.cursor();
        if let Some(layout) = &self.layout
            && let Some(mut point) = layout.position_for_index(cursor)
        {
            // Hit-test outside this visual row so soft wraps count as line breaks.
            point.y += layout.line_height() * 0.5;
            point.x = if end { Pixels::MAX } else { Pixels::MIN };
            return self.index_at(point);
        }
        let text = &self.buffer.text;
        if end {
            text[cursor..].find('\n').map_or(text.len(), |i| cursor + i)
        } else {
            text[..cursor].rfind('\n').map_or(0, |i| i + 1)
        }
    }

    pub fn mouse(
        &mut self,
        position: Point<Pixels>,
        shift: bool,
        clicks: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let index = self.index_at(position);
        if clicks > 1 {
            let text = &self.buffer.text;
            let range = text
                .split_word_bound_indices()
                .find(|(start, word)| clicks == 2 && index < start + word.len())
                .map(|(start, word)| start..start + word.len())
                .unwrap_or(0..text.len());
            self.buffer.set_selection(range);
        } else {
            self.move_to(index, shift);
        }
        self.selection_changed(window, cx);
    }

    pub fn select_slot(&mut self, index: usize, window: &Window, cx: &mut Context<Self>) {
        if let Mode::Digits(limit) = self.mode {
            self.buffer.select_digit(index, limit);
            self.selection_changed(window, cx);
        }
    }

    fn move_to(&mut self, index: usize, extend: bool) {
        self.buffer.cursor = index;
        if !extend {
            self.buffer.anchor = index;
        }
    }

    fn selection_changed(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.reveal_caret = true;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn after_replace(&mut self, edit: Replacement, window: &mut Window, cx: &mut Context<Self>) {
        self.reveal_caret = true;
        if let Some(range) = edit.replaced {
            self.layout = None;
            if let Some(handler) = &self.on_replace {
                handler(&range, &self.buffer.text[edit.inserted], window, cx);
            }
            if let Some(handler) = &self.on_change {
                handler(&self.buffer.text, window, cx);
            }
        }
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    pub fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.buffer.marked.is_some() {
            return;
        }
        let key = &event.keystroke;
        let command = key.modifiers.platform || key.modifiers.control;
        let shift = key.modifiers.shift;
        let selection = self.selection();
        let cursor = self.cursor();
        let text = &self.buffer.text;
        match key.key.as_str() {
            "a" if command => self.buffer.set_selection(0..text.len()),
            "c" | "x" if command => {
                if !selection.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text[selection].to_owned()));
                    if key.key == "x" {
                        self.replace_text_in_range(None, "", window, cx);
                    }
                }
            }
            "v" if command => {
                if let Some(value) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.replace_text_in_range(None, &value, window, cx);
                }
            }
            "left" | "right" | "home" | "end" if !shift && matches!(self.mode, Mode::Digits(_)) => {
                let index = match key.key.as_str() {
                    "left" if !command => selection.start.saturating_sub(1),
                    "right" if !command => selection.end,
                    "left" | "home" => 0,
                    _ => text.len(),
                };
                self.select_slot(index, window, cx);
                cx.stop_propagation();
                window.prevent_default();
                return;
            }
            "left" | "right" => {
                let forward = key.key == "right";
                let end = if key.modifiers.platform {
                    self.line_edge(forward)
                } else if key.modifiers.control || key.modifiers.alt {
                    self.buffer.word_edge(forward)
                } else if !shift && !selection.is_empty() {
                    if forward {
                        selection.end
                    } else {
                        selection.start
                    }
                } else {
                    self.buffer.adjacent(forward)
                };
                self.move_to(end, shift);
            }
            "home" if command => self.move_to(0, shift),
            "end" if command => self.move_to(text.len(), shift),
            "home" | "end" => self.move_to(self.line_edge(key.key == "end"), shift),
            "up" | "down" if self.mode == Mode::Multi && key.modifiers.platform => {
                self.move_to(if key.key == "up" { 0 } else { text.len() }, shift)
            }
            "up" | "down" if self.mode == Mode::Multi => {
                if let Some(layout) = &self.layout
                    && let Some(mut point) = layout.position_for_index(cursor)
                {
                    point.y += layout.line_height() * if key.key == "up" { -0.5 } else { 1.5 };
                    self.move_to(self.index_at(point), shift);
                }
            }
            "backspace" | "delete" => {
                if selection.is_empty() {
                    self.buffer.anchor = self.buffer.adjacent(key.key == "delete");
                }
                self.replace_text_in_range(None, "", window, cx);
            }
            "enter" if self.mode == Mode::Multi && (self.on_submit.is_none() || shift) => {
                self.replace_text_in_range(None, "\n", window, cx);
            }
            "enter" if self.on_submit.is_some() => {
                if let Some(handler) = &self.on_submit {
                    handler(text, window, cx);
                }
            }
            _ => return,
        }
        self.selection_changed(window, cx);
        cx.stop_propagation();
        window.prevent_default();
    }
}

impl EntityInputHandler for Editor {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let bytes = self.buffer.bytes(range);
        *actual = Some(self.buffer.utf16(bytes.clone()));
        Some(self.buffer.text[bytes].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.buffer.utf16(self.selection()),
            reversed: self.buffer.cursor < self.buffer.anchor,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.buffer.set_selection(self.buffer.bytes(range));
        self.selection_changed(window, cx);
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.buffer.text.encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked().map(|range| self.buffer.utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.buffer.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edit = self.buffer.replace(range, text, self.mode);
        self.after_replace(edit, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edit = self.buffer.replace(range, text, self.mode);
        if let Some(selected) = selected {
            let units = self.buffer.utf16(edit.inserted.clone());
            let start = units.start + selected.start.min(units.len());
            let end = units.start + selected.end.min(units.len());
            self.buffer.set_selection(self.buffer.bytes(start..end));
        }
        self.buffer.marked = (!edit.inserted.is_empty()).then(|| edit.inserted.clone());
        self.after_replace(edit, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let Some(layout) = &self.layout else {
            return Some(bounds);
        };
        let bytes = self.buffer.bytes(range);
        let start = layout.position_for_index(bytes.start)?;
        let end = layout.position_for_index(bytes.end)?;
        Some(Bounds::new(
            start,
            size(
                (end.x - start.x).max(px(1.)),
                end.y - start.y + layout.line_height(),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.buffer.utf16(0..self.index_at(point)).end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_ranges_and_graphemes_are_distinct() {
        let mut buffer = Buffer::default();
        buffer.replace(None, "✎🙂e\u{301}", Mode::Single);
        assert_eq!(buffer.bytes(1..3), 3..7);
        assert_eq!(buffer.utf16(3..7), 1..3);
        assert_eq!(buffer.adjacent(false), 7);
        buffer.replace(Some(1..3), "\r\n", Mode::Single);
        assert_eq!(buffer.text, "✎ e\u{301}");
    }

    #[test]
    fn replacements_report_old_and_new_byte_ranges_through_composition() {
        let mut buffer = Buffer::default();
        buffer.replace(None, "x🙂y", Mode::Multi);
        let first = buffer.replace(Some(1..3), "あ", Mode::Multi);
        assert_eq!(first.replaced, Some(1..5));
        buffer.marked = Some(first.inserted);
        let next = buffer.replace(None, "á\r\n", Mode::Multi);
        assert_eq!(next.replaced, Some(1..4));
        assert_eq!(&buffer.text[next.inserted.clone()], "á\n");
        buffer.set_selection(next.inserted);
        let deletion = buffer.replace(None, "", Mode::Multi);
        assert_eq!(deletion.replaced, Some(1..4));
        assert_eq!(deletion.inserted, 1..1);
        assert_eq!(buffer.text, "xy");
        assert!(buffer.replace(None, "", Mode::Multi).replaced.is_none());
    }

    #[test]
    fn otp_paste_filters_and_replaces_the_selection() {
        let mut buffer = Buffer::default();
        buffer.replace(None, "1 2-3456extra7", Mode::Digits(6));
        assert_eq!(buffer.text, "123456");
        buffer.set_selection(2..4);
        buffer.replace(None, "X", Mode::Digits(6));
        assert_eq!(buffer.selection(), 2..4);
        assert_eq!(buffer.text, "123456");
        buffer.replace(None, "999", Mode::Digits(6));
        assert_eq!(buffer.text, "129956");
    }

    #[test]
    fn otp_replaces_filled_slots_and_advances_until_the_last_digit() {
        let mut buffer = Buffer::default();
        let digits = Mode::Digits(6);
        buffer.replace(None, "123", digits);
        assert_eq!(buffer.selection(), 3..3);
        buffer.select_digit(2, 6);
        buffer.replace(None, "8", digits);
        assert_eq!(buffer.text, "128");
        buffer.replace(None, "456", digits);
        assert_eq!(buffer.selection(), 5..6);
        buffer.select_digit(3, 6);
        buffer.replace(None, "9", digits);
        assert_eq!(buffer.text, "128956");
        assert_eq!(buffer.selection(), 4..5);
        buffer.replace(None, "", digits);
        assert_eq!(buffer.text, "12896");
        assert_eq!(buffer.selection(), 3..4);
    }
}
