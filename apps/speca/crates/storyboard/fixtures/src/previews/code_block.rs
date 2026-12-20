use super::Host;
use components::{CodeBlock, CodeBlockVariant, CodeLineVariant, Theme};
use gpui::{AnyElement, Context, HighlightStyle, StyledText, Window, prelude::*, px, rgb};

const CODE: &str = "const change = {\n  title: \"Update navigation\",\n  status: \"draft\",\n}";
pub const CHANGES: &str = "const change = {\n  title: \"Update navigation\",\n  status: \"draft\",\n  status: \"review\",\n}";

// Token colors for the TypeScript and JSX excerpts used in these examples.
pub(super) fn highlight(line: &str, theme: Theme) -> StyledText {
    let (base, keyword, literal, variable, function) = if theme.dark {
        (0xe1e4e8, 0xf97583, 0x9ecbff, 0x79b8ff, 0xb392f0)
    } else {
        (0x24292e, 0xd73a49, 0x032f62, 0x005cc5, 0x6f42c1)
    };
    let mut highlights = Vec::new();
    let mut chars = line.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        let color = if matches!(ch, '"' | '\'' | '`') {
            let mut escaped = false;
            for (_, c) in chars.by_ref() {
                if c == ch && !escaped {
                    break;
                }
                escaped = c == '\\' && !escaped;
            }
            literal
        } else if ch.is_alphabetic() || ch == '_' {
            while chars
                .next_if(|(_, c)| c.is_alphanumeric() || *c == '_')
                .is_some()
            {}
            let end = chars.peek().map_or(line.len(), |&(i, _)| i);
            match &line[start..end] {
                "const" | "export" | "function" | "return" => keyword,
                _ if line[end..].starts_with(['(', '=']) => function,
                _ if ch.is_uppercase() || line[..start].ends_with("const ") => variable,
                _ => base,
            }
        } else if ch == '=' {
            keyword
        } else {
            base
        };
        let end = chars.peek().map_or(line.len(), |&(i, _)| i);
        highlights.push((
            start..end,
            HighlightStyle {
                color: Some(rgb(color).into()),
                ..Default::default()
            },
        ));
    }
    StyledText::new(line.to_owned()).with_highlights(highlights)
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let diff = host.case() == 1;
    let mut block = CodeBlock::new("source", if diff { CHANGES } else { CODE })
        .title("change.ts")
        .small(host.enabled("Small"))
        .wrap(host.enabled("Wrap"))
        .line_numbers(host.enabled("Line numbers"))
        .on_copy(cx.listener(|host, _, _, cx| {
            host.log("Copied change.ts");
            cx.notify();
        }));
    block = if host.enabled("Destructive") {
        block.variant(CodeBlockVariant::Destructive)
    } else {
        block.highlight(highlight)
    };
    if diff {
        block = block
            .line_variant(3, CodeLineVariant::Removed)
            .line_variant(4, CodeLineVariant::Added)
            .footer("1 addition, 1 deletion");
    }
    block
        .render(host.theme())
        .w(px(512.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .max_h_full()
        .into_any_element()
}
