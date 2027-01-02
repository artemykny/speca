use super::{Host, placeholder};
use app::views::{
    entity_view::page,
    source::{
        self,
        outline::{self, Declaration, FileHeader, Layer},
    },
};
use components::{Button, ButtonVariant, Icon, Theme, UiText};
use gpui::{AnyElement, App, Context, Div, HighlightStyle, Window, div, prelude::*, px};
use std::ops::Range;

const FILE: &str = "service.go";
pub(super) const PLACE_ORDER: &str =
    "func (s Service) PlaceOrder(ctx context.Context, cents int) error {";
pub(super) const BODY: [&str; 5] = [
    "    if cents <= 0 {",
    "        return ErrInvalidTotal",
    "    }",
    "    return s.gateway.Charge(ctx, cents)",
    "}",
];
pub(super) const SOURCE: [&str; 13] = [
    "package checkout",
    "",
    "import \"context\"",
    "",
    "type Gateway interface {",
    "    Charge(ctx context.Context, cents int) error",
    "}",
    "",
    "type Service struct {",
    "    gateway Gateway",
    "}",
    "",
    PLACE_ORDER,
];

// Only the syntax scopes in the two fixed source samples are needed here.
pub(super) fn highlight(code: &str, t: Theme) -> Vec<(Range<usize>, HighlightStyle)> {
    let separator = |c: char| !c.is_alphanumeric() && !matches!(c, '_' | '"');
    let mut start = 0;
    let mut spans = Vec::new();
    for part in code.split_inclusive(separator) {
        let offset = start;
        start += part.len();
        let word = part.trim_end_matches(separator);
        let scope = match word {
            "package" | "import" | "type" | "func" | "interface" | "struct" | "if" | "return" => {
                "keyword"
            }
            "int" | "error" => "type",
            "0" => "number",
            "\"context\"" => "string",
            _ if word.starts_with(char::is_uppercase) => "type",
            _ => continue,
        };
        if let Some(style) = source::syntax_style(scope, t) {
            spans.push((offset..offset + word.len(), style));
        }
    }
    spans
}

fn rows(lines: &[&str], start: usize, folded: bool, t: Theme) -> Vec<Div> {
    lines
        .iter()
        .copied()
        .enumerate()
        // All declarations in this sample start at column one.
        .filter(|&(_, line)| !folded || !line.starts_with([' ', '}']))
        .map(|(i, line)| {
            let index = start + i;
            let fold = line
                .ends_with('{')
                .then(|| source::fold_button(index, folded, t));
            let content = source::line()
                .child(source::fragment(line, highlight(line, t)))
                .when(fold.is_some() && folded, |s| {
                    s.child(source::fold_marker(line, t))
                });
            source::numbered_row(index, 1, fold, t)
                .debug_selector(move || format!("source-line-{}", index + 1))
                .child(content)
        })
        .collect()
}

pub fn listing<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let code = [SOURCE.as_slice(), BODY.as_slice()].concat();
    let actions = source::actions(
        [(
            "format",
            Button::new("format", "Format")
                .icon(Icon::TextAlignLeft)
                .variant(ButtonVariant::Outline),
        )],
        Some(code.join("\n")),
        t,
        window,
        cx,
    );
    let listing = rows(&code, 0, host.case() == 1, t);
    let header = source::heading(FILE, "Go source file", Icon::File, t).child(actions);
    let body = source::document(header).child(source::listing(FILE, listing, false, t, window, cx));
    page("source-file", body, t).into_any_element()
}

fn declarations(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    let entries = [
        (
            "Gateway",
            "Go interface",
            Icon::Layers,
            "Charge a payment through the configured provider.",
        ),
        (
            "Service",
            "Go struct",
            Icon::Box,
            "Coordinate checkout and payment.",
        ),
        (
            "Service.PlaceOrder",
            "Go method",
            Icon::Code,
            "Reject invalid totals before charging the card.",
        ),
    ];
    div()
        .flex()
        .flex_col()
        .children(entries.into_iter().map(|(path, kind, icon, brief)| {
            let show = path == "Service.PlaceOrder";
            let detail = show.then(|| {
                let code = [[PLACE_ORDER].as_slice(), BODY.as_slice()].concat();
                source::listing(
                    FILE,
                    rows(&code, SOURCE.len() - 1, false, t),
                    true,
                    t,
                    window,
                    cx,
                )
                .into_any_element()
            });
            let declaration = Declaration {
                path,
                icon,
                peek: show,
                brief: div()
                    .meta_text()
                    .line_height(px(18.))
                    .px(px(5.))
                    .py(px(2.))
                    .text_color(t.muted_foreground)
                    .child(brief)
                    .into_any_element(),
                source: detail,
            };
            div().id(path).child(declaration.render(
                outline::disclosure(path, kind, show, t),
                outline::open_button(path, t),
                t,
            ))
        }))
        .into_any_element()
}

pub fn outline<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let actions = source::actions(
        [
            (
                "build",
                Button::new("build", "Build")
                    .variant(ButtonVariant::Outline)
                    .icon(Icon::Box),
            ),
            (
                "test",
                Button::new("test", "Run tests").icon(Icon::Lightning),
            ),
        ],
        None,
        t,
        window,
        cx,
    );
    let heading = source::heading("checkout", "Go package", Icon::Box, t).child(actions);
    let toolbar = outline::toolbar(Layer::Briefs, String::new(), None, t, window, cx);
    let package = outline::package(
        heading,
        "Validate orders and collect payments.".into(),
        outline::stats(3, 1),
        toolbar,
        t,
    );
    let header = FileHeader {
        path: FILE,
        intent: "Validate the order total and charge the payment method.",
        hidden: false,
        review: None,
        change: None,
    }
    .render(t, None);
    let content = if host.structure() {
        placeholder("Declarations", Icon::Code, t)
            .h(px(230.))
            .into_any_element()
    } else {
        declarations(t, window, cx)
    };
    page(
        "package",
        package.child(outline::file_group(header, Some(content))),
        t,
    )
    .into_any_element()
}
