use super::{FONT, column};
use crate::{entities::file_name, views::entity_view::plain_text};
use components::{Button, ButtonSize, Icon, Input, InputGroup, InputSize, Tabs, Theme, UiText};
use gpui::{AnyElement, App, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px};
use std::rc::Rc;

type Name = &'static str;
type Listener<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Layer {
    #[default]
    Briefs,
    Structure,
    Logic,
}

pub enum FilterAction {
    Select(Layer),
    Filter(String),
}

pub fn toolbar(
    active: Layer,
    query: String,
    on_action: Option<Listener<FilterAction>>,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let labels = &["Briefs", "Structure", "Logic"];
    let mut tabs = Tabs::new("go-layers", labels, active as usize);
    let mut input = Input::new("filter-text", query.clone())
        .size(InputSize::Small)
        .placeholder("Filter files or entities");
    if let Some(listener) = on_action.clone() {
        let select = listener.clone();
        tabs = tabs.on_select(move |i, window, cx| {
            let layer = [Layer::Briefs, Layer::Structure, Layer::Logic][*i];
            select(&FilterAction::Select(layer), window, cx);
        });
        input = input.on_change(move |text, window, cx| {
            listener(&FilterAction::Filter(text.clone()), window, cx);
        });
    }
    let tabs = tabs
        .render(t)
        .aria_label("Package detail")
        .debug_selector(|| "go-layers".into());
    let mut filter = InputGroup::new("go-filter", input)
        .inline_start(Icon::Search.render(14., t.muted_foreground))
        .editor_style(|s| {
            s.meta_text()
                .aria_label("Filter files or entities")
                .debug_selector(|| "go-filter".into())
        });
    if !query.is_empty() {
        let mut clear = Button::icon_action(
            "clear",
            "Clear filter",
            Icon::Close.render(12., t.muted_foreground),
        )
        .size(ButtonSize::IconExtraSmall);
        if let Some(listener) = on_action.clone() {
            clear = clear.on_click(move |_, window, cx| {
                listener(&FilterAction::Filter(String::new()), window, cx)
            });
        }
        filter = filter.inline_end(
            clear
                .render(t)
                .size(px(18.))
                .debug_selector(|| "go-filter-clear".into()),
        );
    }
    let filter = filter
        .render(t, window, cx)
        .border_color(t.border)
        .when_some(on_action, |s, listener| {
            s.on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" && !query.is_empty() {
                    listener(&FilterAction::Filter(String::new()), window, cx);
                    cx.stop_propagation();
                }
            })
        });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(tabs)
        .child(div().w(px(200.)).max_w_full().child(filter))
}

pub fn stats(count: usize, files: usize) -> String {
    format!(
        "{count} {} in {files} {}",
        if count == 1 { "entity" } else { "entities" },
        if files == 1 { "file" } else { "files" }
    )
}

pub fn no_matches(t: Theme) -> Div {
    div()
        .py(px(26.))
        .text_center()
        .text_color(t.muted_foreground)
        .debug_selector(|| "go-no-matches".into())
        .child("No matching files or entities")
}

pub fn package(heading: Div, documentation: String, stats: String, toolbar: Div, t: Theme) -> Div {
    let heading = column().gap(px(3.)).child(heading).child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .text_color(t.muted_foreground)
            .child(documentation)
            .child(div().ml_auto().meta_text().child(stats)),
    );
    column().gap(px(12.)).child(heading).child(toolbar)
}

pub enum FileAction {
    Toggle,
    Open,
}

pub struct FileHeader<'a> {
    pub path: Name,
    pub intent: &'a str,
    pub hidden: bool,
    pub review: Option<bool>,
    pub change: Option<Div>,
}

impl FileHeader<'_> {
    pub fn render(self, t: Theme, on_action: Option<Listener<FileAction>>) -> Div {
        let Self {
            path: file,
            intent,
            hidden,
            review,
            change,
        } = self;
        let mut caret = Button::icon_action(
            ("toggle".into(), file),
            format!("Toggle {}", file_name(file)),
            if hidden {
                Icon::ChevronRight
            } else {
                Icon::ChevronDown
            }
            .render(14., t.muted_foreground),
        )
        .size(ButtonSize::IconExtraSmall);
        if let Some(listener) = on_action.clone() {
            caret = caret.on_click(move |_, window, cx| listener(&FileAction::Toggle, window, cx));
        }
        let caret = caret
            .render(t)
            .debug_selector(move || format!("go-group-{file}"))
            .aria_expanded(!hidden);
        let is_review = review.is_some();
        let raw = review.unwrap_or(false);
        let file_link = div()
            .id(file)
            .role(Role::Link)
            .tab_index(0)
            .cursor_pointer()
            .aria_label(if is_review {
                format!(
                    "{} source of {}",
                    if raw { "Hide" } else { "Show" },
                    file_name(file)
                )
            } else {
                format!("Open {}", file_name(file))
            })
            .when(is_review, |s| s.aria_expanded(raw).role(Role::Button))
            .flex()
            .items_center()
            .gap(px(7.))
            .flex_1()
            .min_w_0()
            .hover(|s| s.text_color(t.blue()))
            .rounded(px(4.))
            .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
            .debug_selector(move || format!("go-link-Source files-{file}"))
            .when_some(on_action, |s, listener| {
                s.on_click(move |_, window, cx| listener(&FileAction::Open, window, cx))
            })
            .child(Icon::File.render(15., t.blue()))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .gap_x(px(14.))
                    .gap_y(px(2.))
                    .child(
                        div()
                            .w(px(118.))
                            .max_w_full()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(file_name(file)),
                    )
                    .child(
                        div()
                            .flex_grow(1.)
                            .flex_basis(px(345.))
                            .min_w_0()
                            .meta_text()
                            .text_color(t.muted_foreground)
                            .child(plain_text(intent)),
                    ),
            )
            .children(change)
            .child(
                if is_review {
                    Icon::GitDiff
                } else {
                    Icon::ArrowSquareOut
                }
                .render(14., if raw { t.blue() } else { t.muted_foreground }),
            );
        div()
            .flex()
            .items_center()
            .pl(px(4.))
            .pr(px(10.))
            .py(px(5.))
            .rounded(px(Theme::RADIUS_MD))
            .bg(t.muted)
            .child(caret)
            .child(file_link)
    }
}

// File groups own the inset between the header and their declarations.
pub fn file_group(header: Div, declarations: Option<AnyElement>) -> Div {
    column().child(header).when_some(declarations, |s, rows| {
        s.child(column().pt(px(4.)).child(rows))
    })
}

// Reveal secondary controls for the active row without shifting the code.
fn on_row_hover(button: Stateful<Div>, t: Theme) -> Stateful<Div> {
    button
        .opacity(0.)
        .group_hover("go-row", |s| s.opacity(1.))
        .focus_visible(|s| s.opacity(1.).shadow(vec![t.focus_ring(0.5)]))
}

pub fn disclosure(path: Name, kind: Name, open: bool, t: Theme) -> Stateful<Div> {
    let name = file_name(path);
    let action = if open { "Collapse" } else { "Expand" };
    div()
        .id("expand")
        .tab_index(0)
        .role(Role::Button)
        .aria_expanded(open)
        .aria_label(format!("{action} {kind} {name}"))
        .cursor_pointer()
        .flex()
        .items_center()
        .min_w_0()
        .rounded(px(4.))
        .min_h(px(22.))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
        .hover(|s| s.text_color(t.blue()).bg(t.accent))
        .debug_selector(move || format!("go-peek-{path}"))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(28.))
                .flex_none()
                .child(
                    if open {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    }
                    .render(13., t.muted_foreground),
                ),
        )
}

pub fn overview(
    button: Stateful<Div>,
    icon: Icon,
    name: Name,
    brief: impl IntoElement,
    t: Theme,
) -> Div {
    let tint = match icon {
        Icon::Code => t.chart[3],
        Icon::CheckCircle | Icon::Lightning | Icon::ChartBar => t.chart[2],
        Icon::Tag => t.chart[4],
        _ => t.blue(),
    };
    let symbol = button.ml(px(-45.)).child(icon.render(15., tint)).child(
        div()
            .ml(px(7.))
            .font_family(FONT)
            .truncate()
            .child(components::selection::text(name)),
    );
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .items_center()
        .pl(px(45.))
        .child(symbol.w(px(276.)).max_w_full())
        .child(
            div()
                .flex_grow(1.)
                .flex_basis(px(310.))
                .min_w_0()
                .child(brief),
        )
}

pub fn row_surface(peek: bool, open: bool, t: Theme) -> Div {
    column()
        .group("go-row")
        .rounded(px(Theme::RADIUS_MD))
        .hover(|s| s.bg(t.muted.opacity(0.6)))
        .when(peek && open, |s| s.bg(t.selection_fill().opacity(0.35)))
}

pub fn comment(button: Stateful<Div>, brief: impl IntoElement, peek: bool, t: Theme) -> Div {
    let collapse = if peek {
        button
    } else {
        on_row_hover(button, t)
    };
    div()
        .flex()
        .items_center()
        .pr(px(5.))
        .items_start()
        .child(collapse)
        .child(
            div()
                .ml(px(22.))
                .font_family(FONT)
                .line_height(px(22.))
                .text_color(t.chart[2])
                .child("//"),
        )
        .child(div().flex_1().min_w_0().child(brief))
}

pub fn open_button(path: Name, t: Theme) -> Stateful<Div> {
    Button::icon_action(
        "open",
        format!("Open {} in a tab", file_name(path)),
        Icon::ArrowSquareOut.render(14., t.muted_foreground),
    )
    .size(ButtonSize::IconExtraSmall)
    .render(t)
    .debug_selector(move || format!("go-open-{path}"))
}

pub struct Declaration {
    pub path: Name,
    pub icon: Icon,
    pub brief: AnyElement,
    pub source: Option<AnyElement>,
    pub peek: bool,
}

impl Declaration {
    pub fn render(self, toggle: Stateful<Div>, open: Stateful<Div>, t: Theme) -> Div {
        let row = row_surface(self.peek, self.source.is_some(), t);
        let open = on_row_hover(open, t);
        match self.source {
            None => {
                let overview = overview(toggle, self.icon, file_name(self.path), self.brief, t);
                row.py(px(5.)).child(
                    div()
                        .flex()
                        .items_center()
                        .pr(px(5.))
                        .child(overview)
                        .child(open),
                )
            }
            Some(source) => {
                let note = comment(toggle, self.brief, self.peek, t).child(open);
                row.pt(px(7.)).child(note).child(source)
            }
        }
    }
}
