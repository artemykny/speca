use super::{Mode, Pane, State, WorkspaceScreen, column, columns, markdown, words};
use components::{CodeBlock, CodeLineVariant, Icon, Table, TableColumn, TableRow, Theme, UiText};
use gpui::{Context, Div, Entity, FontWeight, Role, div, prelude::*, px};
use similar::{Algorithm, DiffTag, capture_diff_slices};

// Keep tables and fenced code together when matching the surrounding prose.
fn blocks(mut source: &str) -> Vec<&str> {
    let mut result = Vec::new();
    while !source.is_empty() {
        let mut lines = source.split_inclusive('\n');
        let first = lines.next().unwrap();
        let mut len = first.len();
        if first.starts_with("```") {
            for line in lines {
                len += line.len();
                if line.trim_end() == "```" {
                    break;
                }
            }
        } else if first.starts_with('|') && lines.clone().next().is_some_and(separator) {
            len += lines
                .take_while(|line| line.starts_with('|'))
                .map(str::len)
                .sum::<usize>();
        }
        let block = source[..len].trim_end_matches(['\n', '\r']);
        if !block.trim().is_empty() {
            result.push(block);
        }
        source = &source[len..];
    }
    result
}

fn separator(line: &str) -> bool {
    line.starts_with('|')
        && line.contains("---")
        && line
            .trim()
            .chars()
            .all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

// Match the structure of a replacement before comparing its words. An inserted
// paragraph should not be paired with the code block that follows it.
fn align<'a>(before: &[&'a str], after: &[&'a str]) -> Vec<(&'a str, &'a str)> {
    fn kind(block: &str) -> &str {
        let first = block.lines().next().unwrap_or_default();
        if first.starts_with("```")
            || (first.starts_with('|') && block.lines().nth(1).is_some_and(separator))
        {
            first
        } else if first.starts_with('#') {
            "#"
        } else {
            ""
        }
    }
    if before == after {
        return before.iter().map(|&s| (s, s)).collect();
    }
    let left: Vec<_> = before.iter().map(|s| kind(s)).collect();
    let right: Vec<_> = after.iter().map(|s| kind(s)).collect();
    let mut pairs = Vec::new();
    for op in capture_diff_slices(Algorithm::Myers, &left, &right) {
        let old = &before[op.old_range()];
        let new = &after[op.new_range()];
        if op.tag() == DiffTag::Equal {
            pairs.extend(old.iter().copied().zip(new.iter().copied()));
        } else {
            pairs.extend(old.iter().map(|&line| (line, "")));
            pairs.extend(new.iter().map(|&line| ("", line)));
        }
    }
    pairs
}

pub(super) fn render(
    field: &'static str,
    old: &str,
    new: &str,
    state: &Entity<State>,
    mode: Mode,
    t: Theme,
    cx: &Context<WorkspaceScreen>,
) -> Div {
    let split = mode == Mode::SideBySide;
    let before = blocks(old);
    let after = blocks(new);
    let mut body = column().gap(px(7.));
    let mut index = 0;
    for op in capture_diff_slices(Algorithm::Patience, &before, &after) {
        let old = &before[op.old_range()];
        let new = &after[op.new_range()];
        let mut start = 0;
        if mode.is_diff() && op.tag() == DiffTag::Equal && old.len() >= 5 {
            // Preserve a heading introducing the next change.
            let count = old.len() - usize::from(old.last().is_some_and(|s| s.starts_with('#')));
            let lines: usize = old[..count].iter().map(|block| block.lines().count()).sum();
            let (button, expanded) =
                super::fold_button(state, (field, op.new_range().start), lines, t, cx);
            body = body.child(button.my(px(5.)));
            if !expanded {
                start = count;
            }
        }
        for (left, right) in align(&old[start..], &new[start..]) {
            let text = if right.is_empty() { left } else { right };
            let mut row = column().id(("block", index));
            if text.starts_with("## ") || text.starts_with("# ") {
                row = row
                    .pt(px(9.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .debug_selector(move || format!("review-heading-{index}"));
            }
            body = body.child(row.child(block(index, left, right, split, t)));
            index += 1;
        }
    }
    body
}

fn block(id: usize, old: &str, new: &str, split: bool, t: Theme) -> Div {
    let text = if new.is_empty() { old } else { new };
    let paired = split && !old.is_empty() && !new.is_empty();
    let content = if text.starts_with("```") {
        code(id, old, new, paired, t)
    } else if text.starts_with('|') && text.lines().nth(1).is_some_and(separator) {
        table(id, old, new, paired, t)
    } else if paired {
        columns(
            prose(old, new, Pane::Before, t),
            prose(old, new, Pane::After, t),
        )
    } else {
        prose(old, new, Pane::Inline, t)
    };
    if split && old.is_empty() {
        columns(div(), content)
    } else if split && new.is_empty() {
        columns(content, div())
    } else {
        content
    }
}

fn prose(old: &str, new: &str, pane: Pane, t: Theme) -> Div {
    let text = if new.is_empty() { old } else { new };
    if old == new {
        return div().child(
            markdown::preview(text, t)
                .id("unchanged")
                .role(Role::Label)
                .aria_label(markdown::plain_text(text)),
        );
    }
    if old.is_empty() || new.is_empty() {
        let (tag, icon, tint) = if old.is_empty() {
            ("Added", Icon::Plus, t.chart[2])
        } else {
            ("Removed", Icon::Minus, t.destructive)
        };
        return div()
            .flex()
            .gap(px(6.))
            .py(px(2.))
            .px(px(4.))
            .rounded(px(Theme::RADIUS_SM))
            .bg(tint.opacity(0.1))
            .child(div().mt(px(4.)).child(icon.render(13., tint)))
            .child(
                markdown::preview(text, t)
                    .flex_1()
                    .id("edit")
                    .role(Role::Label)
                    .aria_label(format!("{tag} · {}", markdown::plain_text(text))),
            );
    }
    words(old, new, pane, t)
}

fn code(id: usize, old: &str, new: &str, split: bool, t: Theme) -> Div {
    fn parts(source: &str) -> Vec<&str> {
        source
            .lines()
            .skip(1)
            .take_while(|s| s.trim_end() != "```")
            .collect::<Vec<_>>()
    }
    let before = parts(old);
    let after = parts(new);
    let source = if new.is_empty() { old } else { new };
    let language = source
        .lines()
        .next()
        .unwrap_or_default()
        .trim_start_matches('`');
    let title = match language {
        "" => "Code",
        "ts" => "TypeScript",
        "json" => "JSON",
        other => other,
    };
    let ops = capture_diff_slices(Algorithm::Patience, &before, &after);
    let render = |pane| {
        let mut lines = Vec::new();
        let mut variants = Vec::new();
        let mut aligned = Vec::new();
        for op in &ops {
            let removed = &before[op.old_range()];
            let added = &after[op.new_range()];
            if op.tag() == DiffTag::Equal {
                lines.extend_from_slice(added);
                continue;
            }
            let start = lines.len();
            if pane != Pane::After {
                for line in removed {
                    lines.push(*line);
                    variants.push((lines.len(), CodeLineVariant::Removed));
                }
            }
            if pane != Pane::Before {
                for line in added {
                    lines.push(*line);
                    variants.push((lines.len(), CodeLineVariant::Added));
                }
            }
            if split {
                lines.resize(start + removed.len().max(added.len()), "");
                let other = if pane == Pane::Before { added } else { removed };
                for (i, &text) in other.iter().enumerate() {
                    aligned.push((start + i + 1, text));
                }
            }
        }
        let description = match pane {
            Pane::Before => format!("Before · {title}\n{}", before.join("\n")),
            Pane::After => format!("After · {title}\n{}", after.join("\n")),
            Pane::Inline if old == new => format!("{title}\n{}", after.join("\n")),
            Pane::Inline => format!(
                "{title}\nBefore\n{}\nAfter\n{}",
                before.join("\n"),
                after.join("\n")
            ),
        };
        // CodeBlock treats a final newline as a terminator. Keep trailing spacer rows.
        let mut source = lines.join("\n");
        if lines.last() == Some(&"") {
            source.push('\n');
        }
        let mut code = CodeBlock::new(("code", id), source)
            .title(title.to_owned())
            .small(true)
            .line_numbers(old == new)
            .wrap(true)
            .copy_button(old == new);
        for (line, other) in aligned {
            code = code.align_line(line, other.to_owned());
        }
        for (line, variant) in variants {
            code = code.line_variant(line, variant);
        }
        div().my(px(3.)).child(
            code.render(t)
                .role(Role::Group)
                .aria_label(description)
                .debug_selector(move || match pane {
                    Pane::Before => format!("review-code-before-{title}"),
                    Pane::After => format!("review-code-after-{title}"),
                    Pane::Inline => "review-code".into(),
                }),
        )
    };
    if split {
        columns(render(Pane::Before), render(Pane::After))
    } else {
        render(Pane::Inline)
    }
}

fn cells(row: &str) -> Vec<&str> {
    row.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

fn table(id: usize, old: &str, new: &str, split: bool, t: Theme) -> Div {
    let source = if new.is_empty() { old } else { new };
    let headings = cells(source.lines().next().unwrap());
    // A single table shares row heights and horizontal scrolling across both halves.
    let panes: &[Pane] = if split {
        &[Pane::Before, Pane::After]
    } else {
        &[Pane::Inline]
    };
    let columns = panes.iter().flat_map(|&pane| {
        headings.iter().enumerate().map(move |(i, &heading)| {
            TableColumn::flex(heading.to_owned(), 1., px(if split { 76. } else { 96. }))
                .divider_before(pane == Pane::After && i == 0)
        })
    });
    let mut table = Table::new(("table", id), columns);
    let before: Vec<_> = old.lines().skip(2).map(cells).collect();
    let after: Vec<_> = new.lines().skip(2).map(cells).collect();
    // A row's first column identifies it even when the remaining cells change.
    fn keys<'a>(rows: &[Vec<&'a str>]) -> Vec<&'a str> {
        rows.iter().map(|row| row[0]).collect()
    }
    for op in capture_diff_slices(Algorithm::Patience, &keys(&before), &keys(&after)) {
        let old = &before[op.old_range()];
        let new = &after[op.new_range()];
        for i in 0..old.len().max(new.len()) {
            let describe = |values: Option<&Vec<&str>>| {
                headings
                    .iter()
                    .zip(values.into_iter().flatten())
                    .map(|(key, value)| format!("{key} · {value}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let description = if split {
                format!(
                    "Before · {}\nAfter · {}",
                    describe(old.get(i)),
                    describe(new.get(i))
                )
            } else {
                describe(new.get(i).or_else(|| old.get(i)))
            };
            let mut row = TableRow::new().aria_label(description);
            for &pane in panes {
                for j in 0..headings.len() {
                    let left = old
                        .get(i)
                        .and_then(|r| r.get(j))
                        .copied()
                        .unwrap_or_default();
                    let right = new
                        .get(i)
                        .and_then(|r| r.get(j))
                        .copied()
                        .unwrap_or_default();
                    let cell = if left == right {
                        div().child(components::selection::text(markdown::plain_text(left)))
                    } else {
                        words(left, right, pane, t).ui_text()
                    };
                    row = row.cell(cell);
                }
            }
            table = table.row(row);
        }
    }
    div()
        .my(px(2.))
        .child(table.render(t).debug_selector(|| "review-table".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_tables_and_code_stay_paired_across_an_inserted_line() {
        let old = blocks("Before\n| Key |\n| --- |\n| old |\n\n```json\n{}\n```");
        let new = blocks("After\n| Key |\n| --- |\n| new |\nAdded\n```json\n{\n\n}\n```");
        assert_eq!(old.len(), 3);
        assert_eq!(new.len(), 4);
        assert_eq!(
            align(&old, &new),
            [
                ("Before", "After"),
                (old[1], new[1]),
                ("", "Added"),
                (old[2], new[3])
            ]
        );
        assert_eq!(align(&new, &old)[2], ("Added", ""));
    }
}
