use std::collections::HashMap;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, ElementId, FontWeight, Hsla, ScrollHandle,
    SharedString, Stateful, StyledText, Window, div, prelude::*, px,
};

use super::Listener;
use crate::{Button, Theme};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeBlockVariant {
    Default,
    Destructive,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum CodeLineVariant {
    #[default]
    Default,
    Added,
    Removed,
    Highlighted,
}

#[derive(IntoElement)]
struct CopyButton {
    source: SharedString,
    theme: Theme,
    color: Hsla,
    floating: bool,
    content_focused: bool,
    listener: Option<Box<Listener<ClickEvent>>>,
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        Button::copy("copy", "Copy", self.source, window, cx)
            .render(Theme {
                foreground: self.color,
                muted: self
                    .theme
                    .foreground
                    .opacity(if self.theme.dark { 0.1 } else { 0.05 }),
                ..self.theme
            })
            .when_some(self.listener, |s, listener| s.on_click(listener))
            .when(self.floating, |s| {
                s.bg(self.theme.background)
                    .shadow(vec![
                        BoxShadow::new(px(0.), px(0.), self.theme.foreground.opacity(0.1))
                            .spread_radius(px(1.)),
                    ])
                    .opacity(if self.content_focused { 1. } else { 0. })
                    .group_hover("code-block", |s| s.opacity(1.))
                    .focus_visible(|s| s.opacity(1.).shadow(vec![self.theme.focus_ring(0.3)]))
            })
    }
}

type HighlightLine = dyn FnMut(&str, Theme) -> StyledText;

#[derive(IntoElement)]
struct CodePanel(CodeBlock, Theme);

impl RenderOnce for CodePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0.panel(self.1, window, cx)
    }
}

pub struct CodeBlock {
    id: ElementId,
    source: SharedString,
    title: Option<AnyElement>,
    actions: Vec<AnyElement>,
    footer: Option<AnyElement>,
    variant: CodeBlockVariant,
    small: bool,
    wrap: bool,
    copy: bool,
    on_copy: Option<Box<Listener<ClickEvent>>>,
    line_numbers: bool,
    start_line: usize,
    variants: HashMap<usize, CodeLineVariant>,
    aligned_lines: HashMap<usize, SharedString>,
    highlight: Option<Box<HighlightLine>>,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            title: None,
            actions: Vec::new(),
            footer: None,
            variant: CodeBlockVariant::Default,
            small: false,
            wrap: false,
            copy: true,
            on_copy: None,
            line_numbers: false,
            start_line: 1,
            variants: HashMap::new(),
            aligned_lines: HashMap::new(),
            highlight: None,
        }
    }

    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn copy_button(mut self, show: bool) -> Self {
        self.copy = show;
        self
    }

    pub fn on_copy(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_copy = Some(Box::new(listener));
        self
    }

    pub fn variant(mut self, variant: CodeBlockVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn line_numbers(mut self, numbered: bool) -> Self {
        self.line_numbers = numbered;
        self
    }

    pub fn start_line(mut self, number: usize) -> Self {
        self.start_line = number;
        self
    }

    /// The line number is absolute, including any offset set with `start_line`.
    pub fn line_variant(mut self, number: usize, variant: CodeLineVariant) -> Self {
        self.variants.insert(number, variant);
        self
    }

    /// Reserve enough height for the corresponding line in an equal-width block.
    pub fn align_line(mut self, number: usize, other: impl Into<SharedString>) -> Self {
        self.aligned_lines.insert(number, other.into());
        self
    }

    /// Receives each line in order, allowing highlighters to preserve grammar state.
    pub fn highlight(mut self, highlight: impl FnMut(&str, Theme) -> StyledText + 'static) -> Self {
        self.highlight = Some(Box::new(highlight));
        self
    }

    pub fn render(self, theme: Theme) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .min_h_0()
            .child(CodePanel(self, theme))
    }

    fn panel(mut self, theme: Theme, window: &mut Window, cx: &mut App) -> Div {
        let state = window.use_state(cx, |_, cx| {
            (cx.focus_handle().tab_stop(true), ScrollHandle::new())
        });
        let (focus, scroll) = state.read(cx);
        let focused = focus.is_focused(window);
        let scroll = scroll.clone();
        let error = self.variant == CodeBlockVariant::Destructive;
        let fg = if error {
            theme.destructive
        } else {
            theme.foreground
        };
        let bg = if error {
            fg.opacity(if theme.dark { 0.1 } else { 0.05 })
        } else {
            theme.muted
        };
        let padding = px(if self.small { 10. } else { 12. });
        let height = px(if self.small { 19.5 } else { 22.75 });
        let numbered = self.line_numbers;
        let has_marks = self
            .variants
            .values()
            .any(|line| matches!(line, CodeLineVariant::Added | CodeLineVariant::Removed));
        let header = self.title.is_some();
        let last = self
            .start_line
            .saturating_add(self.source.lines().count().saturating_sub(1));
        let digits = last.to_string().len() as f32;
        let gutter = px((digits * if self.small { 7.23 } else { 8.43 }).max(24.));
        let lines = self
            .source
            .strip_suffix('\n')
            .unwrap_or(&self.source)
            .split('\n')
            .enumerate()
            .map(|(index, line)| {
                let number = self.start_line.saturating_add(index);
                let variant = self.variants.get(&number).copied().unwrap_or_default();
                let mark = match variant {
                    CodeLineVariant::Added => Some("+"),
                    CodeLineVariant::Removed => Some("−"),
                    _ => None,
                };
                let text = if let Some(highlight) = &mut self.highlight {
                    highlight(line, theme)
                } else {
                    StyledText::new(line.to_owned())
                };
                let text = super::selection::styled(text);
                div()
                    .flex()
                    .flex_none()
                    .relative()
                    .min_h(height)
                    .px(padding)
                    .when(
                        (has_marks || !self.aligned_lines.is_empty()) && !numbered,
                        |s| s.pl(px(22.)),
                    )
                    .when(variant != CodeLineVariant::Default, |s| {
                        s.bg(if variant == CodeLineVariant::Removed {
                            theme.destructive.opacity(0.1)
                        } else if variant == CodeLineVariant::Added {
                            theme.chart[2].opacity(0.15)
                        } else {
                            theme.foreground.opacity(0.05)
                        })
                    })
                    .when_some(mark, |s, mark| {
                        s.child(
                            div()
                                .absolute()
                                .left_1()
                                .text_color(if variant == CodeLineVariant::Removed {
                                    theme.destructive
                                } else {
                                    theme.chart[2]
                                })
                                .child(mark),
                        )
                    })
                    .when(numbered, |s| {
                        s.child(
                            div()
                                .flex_none()
                                .w(gutter)
                                .mr_3()
                                .text_right()
                                .text_color(theme.muted_foreground)
                                .child(number.to_string()),
                        )
                    })
                    .child(
                        if self.wrap
                            && let Some(other) = self.aligned_lines.get(&number)
                        {
                            // Overlap the two measurements so the taller line sizes both rows.
                            let layer = || div().col_start(1).row_start(1).min_w_0();
                            div()
                                .grid()
                                .grid_cols(1)
                                .flex_1()
                                .min_w_0()
                                .whitespace_normal()
                                .child(layer().invisible().child(other.clone()))
                                .child(layer().child(text))
                        } else {
                            div()
                                .when_else(
                                    self.wrap,
                                    |s| s.min_w_0().whitespace_normal(),
                                    |s| s.flex_none().whitespace_nowrap(),
                                )
                                .child(text)
                        },
                    )
            });
        let content = div()
            .id("code")
            .track_focus(focus)
            .aria_label("Code")
            .min_h_0()
            .min_w_0()
            .overflow_scroll()
            .track_scroll(&scroll)
            .on_key_down(move |event, window, cx| {
                let mut offset = scroll.offset();
                let max = scroll.max_offset();
                let page = scroll.bounds().size.height * 0.875;
                match event.keystroke.key.as_str() {
                    "left" => offset.x += px(40.),
                    "right" => offset.x -= px(40.),
                    "up" => offset.y += px(40.),
                    "down" => offset.y -= px(40.),
                    "home" => offset.y = px(0.),
                    "end" => offset.y = -max.y,
                    "space" if event.keystroke.modifiers.shift => offset.y += page,
                    "pageup" => offset.y += page,
                    "pagedown" | "space" => offset.y -= page,
                    _ => return,
                }
                offset.x = offset.x.clamp(-max.x, px(0.));
                offset.y = offset.y.clamp(-max.y, px(0.));
                if offset != scroll.offset() {
                    scroll.set_offset(offset);
                    window.refresh();
                    cx.stop_propagation();
                }
            })
            .flex()
            .flex_col()
            .font_family(if cfg!(target_os = "macos") {
                "Menlo"
            } else {
                "monospace"
            })
            .line_height(height)
            .pt(if header { padding / 2. } else { padding })
            .pb(if self.footer.is_some() {
                padding / 2.
            } else {
                padding
            })
            .children(lines);
        let actions = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .children(self.actions)
            .when(self.copy, |s| {
                s.child(CopyButton {
                    source: self.source.clone(),
                    theme,
                    color: if error {
                        theme.destructive
                    } else {
                        theme.muted_foreground
                    },
                    floating: !header,
                    content_focused: focused,
                    listener: self.on_copy,
                })
            });
        let ring = if focused && window.last_input_was_keyboard() {
            theme.focus_ring(0.3)
        } else if error {
            BoxShadow::new(
                px(0.),
                px(0.),
                fg.opacity(if theme.dark { 0.2 } else { 0.15 }),
            )
            .spread_radius(px(1.))
        } else {
            theme.surface_ring()
        };
        div()
            .group("code-block")
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .rounded(px(if self.small {
                Theme::RADIUS_LG
            } else {
                Theme::RADIUS_XL
            }))
            .bg(bg)
            .shadow(vec![ring])
            .text_color(fg)
            .text_size(px(if self.small { 12. } else { 14. }))
            .line_height(px(if self.small { 16. } else { 20. }))
            .map(|s| {
                if let Some(title) = self.title {
                    s.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_2()
                            .px(padding)
                            .pt(padding)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(title),
                            )
                            .child(actions.my(px(-4.)).mr(px(-6.))),
                    )
                    .child(content)
                } else {
                    let offset = padding - px(4.);
                    s.child(content)
                        .child(actions.absolute().top(offset).right(offset))
                }
            })
            .when_some(self.footer, |s, footer| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px(padding)
                        .pb(padding)
                        .text_color(theme.muted_foreground)
                        .child(footer),
                )
            })
    }
}
