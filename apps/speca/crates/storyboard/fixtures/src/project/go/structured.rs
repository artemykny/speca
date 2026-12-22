mod input;

use super::{
    Name,
    links::{self, Link},
    source, syntax,
    view::column,
};
use app::models::inspector::Group::Content;
use app::{
    WorkspaceScreen,
    entities::file_name,
    views::{entity_view::inline_description, window_layout::open_file},
};
use components::{Icon, Orientation, ScrollArea, TextInput, Theme, UiText};
use gpui::{Context, Div, HighlightStyle, Role, Stateful, StyledText, Window, div, prelude::*, px};
use std::{collections::HashMap, ops::Range};

const HEIGHT: f32 = 21.;
pub(super) const FONT: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "monospace"
};

pub(super) struct Peek {
    pub logic: bool,
    pub toggle: Option<Stateful<Div>>,
}

pub(super) struct Code {
    text: String,
    tabs: Vec<usize>,
    advance: f32,
    styles: Vec<(Range<usize>, HighlightStyle)>,
    layout: links::Layout,
    theme: Theme,
}

impl Code {
    pub(super) fn load(
        g: &WorkspaceScreen,
        file: Name,
        window: &Window,
        cx: &Context<WorkspaceScreen>,
    ) -> Self {
        let model = g.session().inspector.read(cx);
        let source = source::source(model, file);
        let tabs = source
            .match_indices('\t')
            .enumerate()
            .map(|(index, (pos, _))| pos + index * 3)
            .collect();
        let text = source.replace('\t', "    ");
        let tree = syntax::parse(&text);
        let system = window.text_system();
        let font = system.resolve_font(&gpui::font(FONT));
        let advance = system
            .advance(font, px(13.), 'M')
            .ok()
            .map(|size| f32::from(size.width))
            .filter(|width| *width > 1.)
            .unwrap_or(7.85);
        Self {
            advance,
            tabs,
            styles: source::highlight_tree(&text, &tree, g.theme),
            layout: links::layout(model, file, &text, &tree),
            text,
            theme: g.theme,
        }
    }

    fn raw_offset(&self, pos: usize) -> usize {
        pos - 3 * self.tabs.partition_point(|&tab| tab < pos)
    }

    fn highlights(
        &self,
        span: Range<usize>,
    ) -> impl Iterator<Item = (Range<usize>, HighlightStyle)> {
        let start = span.start;
        let end = span.end;
        self.styles.iter().filter_map(move |(range, style)| {
            let from = range.start.max(start);
            let to = range.end.min(end);
            (from < to).then(|| (from - start..to - start, *style))
        })
    }

    fn fragment(&self, span: Range<usize>) -> StyledText {
        StyledText::new(self.text[span.clone()].to_owned()).with_highlights(self.highlights(span))
    }

    fn link(
        &self,
        start: usize,
        link: &Link,
        overlay: bool,
        cx: &Context<WorkspaceScreen>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let target = link.target;
        let member = link.field;
        let token = &self.text[start..link.end];
        let (label, selector) = match (member, link.declaration) {
            (Some(_), true) => (
                format!("Edit {}.{token}", file_name(target)),
                format!("go-member-{target}/{token}"),
            ),
            (Some(_), false) => (
                format!("Open {}.{token}", file_name(target)),
                format!("go-reference-{target}/{token}"),
            ),
            (None, true) => (
                format!("Open {}", file_name(target)),
                format!("go-declaration-{target}"),
            ),
            (None, false) => (
                format!("Open {}", file_name(target)),
                format!("go-reference-{target}"),
            ),
        };
        div()
            .id(("symbol", start))
            .role(Role::Link)
            .aria_label(label)
            .debug_selector(move || selector)
            .tab_index(0)
            .cursor_pointer()
            .flex_none()
            .rounded(px(3.))
            .text_color(if link.declaration {
                t.blue()
            } else {
                t.foreground.blend(t.blue().opacity(0.7))
            })
            .hover(|s| {
                if overlay {
                    s.bg(t.selection_fill().opacity(0.35))
                        .border_b_1()
                        .border_color(t.blue())
                } else {
                    s.bg(t.selection_fill()).text_color(t.blue()).underline()
                }
            })
            .focus_visible(|s| {
                s.bg(t.selection_fill())
                    .underline()
                    .shadow(vec![t.focus_ring(0.5)])
            })
            .on_click(cx.listener(move |g, _, window, cx| {
                open_file(g, target, cx);
                if let Some(index) = member
                    && g.sidebar.catalog.document(target).external_source.is_none()
                {
                    let focus = g.session().editor.update(cx, |state, cx| {
                        state.set_collapsed(target, target, false);
                        state.item_focus(target, Some(index), cx)
                    });
                    window.focus(&focus, cx);
                }
            }))
            .when_else(
                overlay,
                |s| {
                    s.w(px(self.advance * token.chars().count() as f32))
                        .h(px(HEIGHT))
                },
                |s| s.child(token.to_owned()),
            )
    }

    fn line(
        &self,
        g: &WorkspaceScreen,
        span: Range<usize>,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> (input::Piece, usize) {
        let mut line = div()
            .flex()
            .flex_none()
            .items_center()
            .whitespace_nowrap()
            .font_family(FONT)
            .text_size(px(13.))
            .line_height(px(HEIGHT));
        let mut cursor = span.start;
        let mut lines = 1;
        let mut extra = 0;
        let mut error = None;
        while cursor <= span.end {
            let edit = self.layout.regions.0.range(cursor..=span.end).next();
            let link = self.layout.links.range(cursor..span.end).next();
            let next = edit
                .map_or(usize::MAX, |(&k, _)| k)
                .min(link.map_or(usize::MAX, |(&k, _)| k));
            if cursor < next.min(span.end) {
                line = line.child(self.fragment(cursor..next.min(span.end)));
            }
            if let Some((&start, part)) = edit
                && start == next
            {
                let piece = self.input(g, part, window, cx);
                lines = lines.max(piece.lines);
                extra += self.text[part.span.clone()].matches('\n').count();
                error = error.or(piece.error);
                line = line.child(piece.view);
                cursor = part.span.end;
                if cursor == start {
                    break;
                }
            } else if let Some((_, link)) = link {
                line = line.child(self.link(next, link, false, cx));
                cursor = link.end;
            } else {
                break;
            }
        }
        (
            input::Piece {
                view: line,
                lines,
                error,
            },
            extra,
        )
    }
}

fn fold_button(
    index: usize,
    file: Name,
    key: Name,
    closed: bool,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let icon = if closed {
        Icon::ChevronRight
    } else {
        Icon::ChevronDown
    };
    let action = if closed { "Expand" } else { "Fold" };
    div()
        .id(("fold", index))
        .role(Role::Button)
        .aria_label(format!("{action} line {}", index + 1))
        .aria_expanded(!closed)
        .debug_selector(move || format!("go-fold-{}", index + 1))
        .tab_index(0)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .size(px(18.))
        .rounded(px(4.))
        .hover(|s| s.bg(t.accent))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.session()
                .editor
                .update(cx, |state, _| state.set_collapsed(file, key, !closed));
            cx.notify();
        }))
        .child(icon.render(12., t.muted_foreground))
}

fn number(index: usize, t: Theme) -> Div {
    div()
        .w(px(27.))
        .pr(px(6.))
        .text_right()
        .flex_none()
        .meta_text()
        .font_family(FONT)
        .text_color(t.muted_foreground)
        .child((index + 1).to_string())
}

fn row(t: Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .min_w_full()
        .h(px(HEIGHT))
        .items_center()
        .hover(|s| s.bg(t.muted.opacity(0.65)))
}

fn description<const WRAP: bool>(
    g: &WorkspaceScreen,
    owner: Name,
    index: usize,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let focus = window
        .use_keyed_state(
            gpui::SharedString::from(format!("description-focus-{owner}-{index}")),
            cx,
            |_, cx| cx.focus_handle().tab_index(0).tab_stop(true),
        )
        .read(cx)
        .clone();
    let model = g.session().inspector.read(cx);
    let collection = super::member_field(model.catalog().kind(owner)).unwrap();
    let member = &model.value(owner, Content, collection).unwrap()[index];
    let name = member["Name"].as_str().unwrap().to_owned();
    let selector = format!("description-{owner}/{name}");
    let value = member["Description"].as_str().unwrap();
    let t = g.theme;
    let focused = focus.is_focused(window);
    let mut colors = t;
    if !focused {
        colors.foreground = t.muted_foreground;
    }
    let input = TextInput::<WRAP>::new((owner, index), value.to_owned())
        .focus_handle(&focus)
        .bordered(false)
        .placeholder("Add description")
        .on_change(cx.listener(move |g, value: &String, _, cx| {
            g.session().inspector.update(cx, |model, _| {
                source::describe_member(model, owner, index, value)
            });
            cx.notify();
        }))
        .render(colors, window, cx)
        .aria_label(format!("Description for {}.{name}", file_name(owner)))
        .debug_selector(move || selector)
        .px(px(5.))
        .when_else(WRAP, |s| s.min_h_0().py(px(2.)), |s| s.h(px(20.)))
        .rounded(px(4.))
        .meta_text()
        .hover(|s| s.bg(t.muted))
        .when(focused, |s| s.bg(t.muted).shadow(vec![t.focus_ring(0.35)]));
    div()
        .when_else(
            WRAP,
            |s| {
                s.pl(px(26.))
                    .flex_grow(1.)
                    .flex_basis(px(238.))
                    .max_w(px(365.))
                    .min_w_0()
            },
            |s| s.ml(px(12.)).w(px(350.)).flex_none(),
        )
        .child(input)
}

impl Code {
    pub(super) fn render(
        &self,
        g: &WorkspaceScreen,
        path: Name,
        mut peek: Option<Peek>,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Stateful<Div> {
        let t = g.theme;
        let code = self;
        let text = &self.text;
        let selection = if peek.is_some() {
            self.layout.ranges[path].clone()
        } else {
            source::range(path, text)
        };
        // Keep descriptions aligned within a declaration even when signatures vary in length.
        let mut widths = HashMap::<Name, f32>::new();
        for (index, line) in text.lines().enumerate() {
            if let Some(members) = code.layout.descriptions.get(&index) {
                let width = widths.entry(members[0].0).or_insert(244.);
                // Include the click target beside linked field types in the common width.
                let padding =
                    if peek.is_some() && g.sidebar.catalog.kind(members[0].0) == "Go struct" {
                        input::TYPE_PADDING
                    } else {
                        0.
                    };
                *width = width.max(line.chars().count() as f32 * self.advance + padding);
            }
        }
        let mut body = column()
            .id("structured-go")
            .debug_selector(|| "structured-go".into())
            .w_full()
            .items_start()
            .when(peek.is_none(), |s| {
                s.border_t_1()
                    .border_color(t.border)
                    .py(px(12.))
                    .overflow_x_scroll()
            })
            .restrict_scroll_to_axis();
        let mut offset = 0;
        let mut skip = 0;
        for (index, raw) in text.split_inclusive('\n').enumerate() {
            let line = raw.trim_end_matches(['\r', '\n']);
            let span = offset..offset + line.len();
            offset += raw.len();
            if index < skip || offset <= selection.start || span.start >= selection.end {
                continue;
            }
            if peek.is_none()
                && let Some(&(owner, last)) = code.layout.comments.get(&index)
                && (last.is_some()
                    || owner == path
                    || matches!(
                        g.sidebar.catalog.kind(owner),
                        "Go struct" | "Go interface" | "Go type" | "Go type alias"
                    ))
            {
                let input =
                    inline_description::<false>(g, owner, super::super::fields::INTENT, window, cx)
                        .font_family(FONT)
                        .text_size(px(13.))
                        .line_height(px(HEIGHT));
                body = body.child(
                    row(t)
                        .w_full()
                        .when_else(
                            last.is_some(),
                            |s| {
                                s.child(number(index, t))
                                    .child(div().w(px(23.)).flex_none())
                            },
                            |s| s.child(div().w(px(50.)).flex_none()),
                        )
                        .child(
                            div()
                                .font_family(FONT)
                                .text_size(px(13.))
                                .text_color(t.muted_foreground)
                                .child("//"),
                        )
                        .child(div().ml(px(2.)).min_w(px(310.)).flex_1().child(input)),
                );
                if let Some(end) = last {
                    skip = end + 1;
                    continue;
                }
            }
            let descriptions = code.layout.descriptions.get(&index);
            let (piece, extra) = code.line(g, span, window, cx);
            let mut content = piece.view;
            skip = index + 1 + extra;
            let mut gutter = div().w(px(23.)).flex_none();
            if let Some(&(last, key)) = code.layout.folds.get(&index) {
                let closed = if let Some(peek) = &mut peek {
                    if let Some(toggle) = peek.toggle.take() {
                        gutter = gutter.child(toggle);
                        !peek.logic
                    } else {
                        false
                    }
                } else {
                    let closed = g.session().editor.read(cx).collapsed(path, key);
                    gutter = gutter.child(fold_button(index, path, key, closed, t, cx));
                    closed
                };
                if closed {
                    skip = last + 1;
                    let closing = if line.trim_end().ends_with('(') {
                        " … )"
                    } else {
                        " … }"
                    };
                    content = content.child(div().text_color(t.muted_foreground).child(closing));
                }
            }
            let mut line = row(t)
                .h(px(HEIGHT * piece.lines as f32))
                .child(
                    column().children(
                        (index..index + piece.lines)
                            .map(|i| number(i, t).h(px(HEIGHT)).line_height(px(HEIGHT))),
                    ),
                )
                .child(gutter);
            if let Some(members) = descriptions {
                let width = px(widths[members[0].0]);
                let content = content.min_w(width);
                if peek.is_some() {
                    // Keep the source gutter with the field when its notes need a second line.
                    let fields = div()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .flex_1()
                        .min_w(width)
                        .child(content)
                        .children(members.iter().map(|&(owner, index)| {
                            description::<true>(g, owner, index, window, cx)
                        }));
                    line = line
                        .w_full()
                        .min_w(width + px(50.))
                        .h_auto()
                        .min_h(px(HEIGHT))
                        .items_start()
                        .child(fields);
                } else {
                    line =
                        line.child(content)
                            .children(members.iter().map(|&(owner, index)| {
                                description::<false>(g, owner, index, window, cx)
                            }));
                }
            } else {
                line = line.child(content);
            }
            body = body.child(line);
            if let Some(error) = piece.error {
                body = body.child(input::warning(error, t));
            }
        }
        if peek.is_none() {
            return body;
        }
        let handle = window
            .use_keyed_state("snippet-scroll", cx, |_, _| gpui::ScrollHandle::new())
            .read(cx)
            .clone();
        ScrollArea::new("snippet", &handle)
            .orientation(Orientation::Horizontal)
            .auto_hide(true)
            .render_with_viewport(body.pb(px(10.)), t, window, cx)
            .tab_stop(handle.max_offset().x > px(0.))
            .aria_label(format!("Source of {}", file_name(path)))
            .w_full()
            .flex_none()
    }
}
