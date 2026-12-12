use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{CodeBlock, CodeBlockVariant, CodeLineVariant, Icon, Theme};
use gpui::{AnyElement, Context, HighlightStyle, StyledText, Window, prelude::*, px, rgb};

pub(super) const STORY: Story = Story::component(
    "Code block",
    Icon::Code,
    "Inspect, wrap or copy a source excerpt.",
    render,
)
.controls(&[
    Control::Toggle("Line numbers", true),
    Control::Toggle("Small", false),
    Control::Toggle("Wrap", false),
    Control::Toggle("Destructive", false),
])
.cases(&["Source", "Changes"]);

const CODE: &str = "const change = {\n  title: \"Update navigation\",\n  status: \"draft\",\n}";
const CHANGES: &str = "const change = {\n  title: \"Update navigation\",\n  status: \"draft\",\n  status: \"review\",\n}";

// Token colors for the TypeScript and JSX excerpts used in these stories.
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

fn render(gallery: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let diff = gallery.story.case == 1;
    let mut block = CodeBlock::new("source", if diff { CHANGES } else { CODE })
        .title("change.ts")
        .small(gallery.story.enabled("Small"))
        .wrap(gallery.story.enabled("Wrap"))
        .line_numbers(gallery.story.enabled("Line numbers"))
        .on_copy(cx.listener(|gallery, _, _, cx| {
            gallery.story.log("Copied change.ts");
            cx.notify();
        }));
    block = if gallery.story.enabled("Destructive") {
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
        .render(gallery.theme)
        .w(px(512.).min(window.viewport_size().width * 0.85))
        .max_w_full()
        .max_h_full()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::StoryState;
    use gpui::{KeyUpEvent, Keystroke, TestAppContext};

    #[gpui::test]
    fn copying_omits_rendered_line_numbers_and_marks(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(window, cx);
            gallery.story = StoryState::new(&STORY, 1);
            gallery.expanded = true;
            gallery
        });
        cx.simulate_keystrokes("shift-tab shift-tab enter");
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        gallery.read_with(cx, |gallery, cx| {
            assert_eq!(
                cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some(CHANGES)
            );
            assert_eq!(gallery.story.actions.front().unwrap(), "Copied change.ts");
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(3));
        cx.run_until_parked();
    }
}
