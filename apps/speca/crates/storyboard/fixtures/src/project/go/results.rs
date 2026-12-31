use super::{MODULE, Name, sidebar, source, structured::FONT, view::column};
use app::{
    WorkspaceScreen,
    entities::file_name,
    models::inspector::Inspector,
    views::window_layout::{open_file, open_result},
};
use components::{
    Button, ButtonSize, ButtonVariant, CodeBlock, Collapsible, Icon, Table, TableColumn, TableRow,
    Theme, UiText,
};
use gpui::{AnyElement, Context, Div, FontWeight, Window, div, prelude::*, px};

#[derive(Clone, Copy)]
struct Action {
    operation: Name,
    label: Name,
    title: Name,
    icon: Icon,
}

impl Action {
    fn new(operation: Name, kind: Name) -> Self {
        let (label, title, icon) = match operation {
            "build" => ("Build", "Build", Icon::Box),
            "test" if kind == "Go test" => ("Run test", "Test", Icon::Lightning),
            "test" => ("Run tests", "Tests", Icon::Lightning),
            "example" => ("Run example", "Example", Icon::Lightning),
            "fuzz" => ("Run fuzz test", "Fuzz test", Icon::Lightning),
            "benchmark" => ("Run benchmark", "Benchmark", Icon::ChartBar),
            "format" => ("Format", "Format", Icon::TextAlignLeft),
            "find_usages" => ("Find usages", "Usages", Icon::Search),
            "implementations" => ("Implementations", "Implementations", Icon::Layers),
            _ => unreachable!(),
        };
        Self {
            operation,
            label,
            title,
            icon,
        }
    }

    fn launch(self, g: &WorkspaceScreen, path: Name, cx: &mut Context<WorkspaceScreen>) {
        let run = Run::new(g.session().inspector.read(cx), path, self);
        let console = cx.new(|_| false);
        open_result(
            g,
            path,
            self.title,
            move |g, id, _, cx| run.render(g, id, &console, cx),
            cx,
        );
    }
}

pub(super) fn actions(
    g: &WorkspaceScreen,
    path: Name,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let kind = catalog.kind(path);
    let operations = if catalog.document(path).external_source.is_some() {
        &["find_usages"][..]
    } else {
        catalog.custom_type(kind).unwrap().operations
    };
    let mut bar = div()
        .ml_auto()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .debug_selector(|| "go-actions".into());
    for &op in operations {
        if op == "format" && !g.can_edit(path, cx) {
            continue;
        }
        let action = Action::new(op, kind);
        let variant = if matches!(op, "test" | "fuzz" | "example" | "benchmark") {
            ButtonVariant::Default
        } else {
            ButtonVariant::Outline
        };
        bar = bar.child(
            Button::new(op, action.label)
                .icon(action.icon)
                .variant(variant)
                .size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |g, _, _, cx| action.launch(g, path, cx)))
                .render(t)
                .debug_selector(move || format!("go-operation-{op}")),
        );
    }
    if !matches!(kind, "Go module" | "Go package") {
        let text = source::source(g.session().inspector.read(cx), source::file(path));
        bar = bar.child(
            Button::copy(
                "copy-go",
                "Copy source",
                text[source::range(path, text)].to_owned(),
                window,
                cx,
            )
            .render(t)
            .debug_selector(|| "go-copy".into()),
        );
    }
    bar
}

// A result is a snapshot of the targets at launch. Only the links resolve live.
struct Run {
    path: Name,
    action: Action,
    targets: Vec<Name>,
    command: Option<String>,
}

fn relative(path: Name) -> Name {
    path.strip_prefix("Code/").unwrap_or(path)
}

fn target(path: Name) -> String {
    if path == MODULE {
        "./...".into()
    } else {
        format!(".{}", &path[MODULE.len()..])
    }
}

impl Run {
    fn new(model: &Inspector, path: Name, action: Action) -> Self {
        let catalog = model.catalog();
        let name = file_name(path);
        let children = || {
            catalog
                .entries
                .iter()
                .copied()
                .filter(|p| p.strip_prefix(path).is_some_and(|s| s.starts_with('/')))
        };
        let targets = match action.operation {
            "find_usages" | "implementations" => {
                sidebar::references(model, path, action.operation == "implementations")
            }
            "build" if path == MODULE => children()
                .filter(|&p| catalog.kind(p) == "Go package")
                .collect(),
            "test" if catalog.kind(path) != "Go test" => children()
                .filter(|&p| matches!(catalog.kind(p), "Go test" | "Go example" | "Go fuzz test"))
                .collect(),
            _ => vec![path],
        };
        let package = || target(catalog.parent(source::file(path)).unwrap());
        let command = match action.operation {
            "test" if catalog.kind(path) != "Go test" => {
                Some(format!("go test -v {}", target(path)))
            }
            "test" | "example" => Some(format!("go test -v -run '^{name}$' {}", package())),
            "benchmark" => Some(format!("go test -run '^$' -bench '^{name}$' {}", package())),
            "fuzz" => Some(format!(
                "go test -run '^$' -fuzz '^{name}$' -fuzztime 1s {}",
                package()
            )),
            "build" => Some(format!("go build {}", target(path))),
            "format" => Some(format!("gofmt -w {}", target(path))),
            _ => None,
        };
        Self {
            path,
            action,
            targets,
            command,
        }
    }

    fn status(&self) -> Name {
        match self.action.operation {
            "build" => "Built",
            "format" => "Formatted",
            _ => "Passed",
        }
    }

    // Deterministic sample timings for the Storyboard fixture.
    fn millis(&self, index: usize) -> usize {
        match self.action.operation {
            "build" => 84 + index * 17,
            "benchmark" => 1140,
            "fuzz" => 1000,
            "format" => 3,
            _ => [8, 4, 12, 2, 6, 3, 1][index % 7],
        }
    }

    fn log(&self, command: &str) -> String {
        let mut lines = vec![format!("$ {command}")];
        for (i, &path) in self.targets.iter().enumerate() {
            let name = file_name(path);
            lines.push(match self.action.operation {
                "build" => format!("Built {}", relative(path)),
                "format" => format!("Formatted {name}"),
                "benchmark" => format!("{name}    1000000    1140 ns/op"),
                "fuzz" => format!("{name}    4280 executions"),
                _ => format!(
                    "=== RUN   {name}\n--- PASS: {name} ({:.3}s)",
                    self.millis(i) as f32 / 1000.
                ),
            });
        }
        match self.action.operation {
            "build" => lines.push("Build succeeded".into()),
            "format" => (),
            _ => lines.push("PASS".into()),
        }
        lines.join("\n")
    }

    fn summary(&self) -> String {
        let n = self.targets.len();
        match self.action.operation {
            "build" => format!(
                "Build succeeded   ·   {n} {}",
                if n == 1 { "package" } else { "packages" }
            ),
            "format" => "1 file formatted".into(),
            "benchmark" => "1,140 ns/op   ·   1,000,000 iterations".into(),
            "fuzz" => "4,280 executions   ·   0 failures".into(),
            "find_usages" | "implementations" => {
                format!("{n} {}", if n == 1 { "match" } else { "matches" })
            }
            _ => format!("{n} passed   ·   0 failed"),
        }
    }

    fn table(&self, g: &WorkspaceScreen, cx: &Context<WorkspaceScreen>) -> impl IntoElement {
        let t = g.theme;
        let catalog = &g.sidebar.catalog;
        let execution = self.command.is_some();
        let label = self.action.title;
        let first = match self.action.operation {
            "build" => "Package",
            "format" => "File",
            "find_usages" | "implementations" => "Entity",
            "test" => "Test",
            _ => label,
        };
        let mut columns = vec![TableColumn::flex(first, 1., px(138.))];
        if execution {
            columns.extend(["Duration".into(), "Status".into()]);
        } else {
            columns.push("Kind".into());
        }
        columns.push("".into());
        let mut table = Table::new("go-results", columns);
        for (index, &path) in self.targets.iter().enumerate() {
            let key = catalog.key(path);
            let kind = catalog.kind(key);
            let title = if kind == "Go package" {
                relative(path)
            } else {
                file_name(path)
            };
            let detail = match kind {
                "Go package" => {
                    let files = catalog
                        .members(path, "Files")
                        .filter(|p| !p.ends_with("_test.go"))
                        .count();
                    format!(
                        "{files} source {}",
                        if files == 1 { "file" } else { "files" }
                    )
                }
                "Go source file" => relative(catalog.parent(path).unwrap()).into(),
                _ if catalog.kind(self.path) == "Go package" => {
                    file_name(source::file(path)).to_owned()
                }
                _ => relative(source::file(path)).to_owned(),
            };
            let name = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_y(px(2.))
                .gap_x(px(14.))
                .child(
                    div()
                        .flex_grow(1.)
                        .flex_basis(px(236.))
                        .min_w_0()
                        .font_family(FONT)
                        .text_color(t.blue())
                        .child(title),
                )
                .child(
                    div()
                        .flex_grow(1.)
                        .flex_basis(px(190.))
                        .min_w_0()
                        .meta_text()
                        .text_color(t.muted_foreground)
                        .child(detail),
                )
                .debug_selector(move || format!("go-link-{label}-{path}"));
            let mut row = TableRow::new()
                .id(path)
                .aria_label(format!("Open {title}"))
                .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)))
                .cell(name);
            if execution {
                row = row
                    .cell(
                        div()
                            .meta_text()
                            .child(format!("{} ms", self.millis(index))),
                    )
                    .cell(status(self.status(), t));
            } else {
                row = row.cell(div().meta_text().text_color(t.muted_foreground).child(kind));
            }
            table = table.row(row.cell(Icon::ArrowSquareOut.render(13., t.muted_foreground)));
        }
        table
            .render(t)
            .restrict_scroll_to_axis()
            .aria_label(format!("{label} results"))
    }

    fn render(
        &self,
        g: &WorkspaceScreen,
        id: usize,
        console: &gpui::Entity<bool>,
        cx: &mut Context<WorkspaceScreen>,
    ) -> AnyElement {
        let t = g.theme;
        let path = self.path;
        let action = self.action;
        let simulation = self.command.is_some();
        let back = Button::new(
            "source",
            if matches!(g.sidebar.catalog.kind(path), "Go module" | "Go package") {
                relative(path)
            } else {
                file_name(path)
            },
        )
        .icon(Icon::ArrowLeft)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)))
        .render(t)
        .ml(px(-6.))
        .text_color(t.muted_foreground)
        .debug_selector(|| "go-result-source".into());
        let again = Button::new("rerun", if simulation { "Run again" } else { "Refresh" })
            .icon(Icon::ArrowClockwise)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::ExtraSmall)
            .on_click(cx.listener(move |g, _, _, cx| action.launch(g, path, cx)))
            .render(t)
            .debug_selector(|| "go-rerun".into());
        let toolbar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(back)
            .child(again);
        let heading = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(action.icon.render(18., t.blue()))
            .child(
                div()
                    .heading_text()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(action.title),
            )
            .child(div().text_color(t.muted_foreground).child(format!("#{id}")))
            .when(simulation, |s| {
                s.child(
                    div()
                        .ml_auto()
                        .meta_text()
                        .text_color(t.muted_foreground)
                        .child("Simulated run"),
                )
            });
        let mut summary = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .child(div().font_weight(FontWeight::MEDIUM).child(self.summary()));
        if simulation {
            let time = (0..self.targets.len())
                .map(|i| self.millis(i))
                .sum::<usize>();
            summary = summary
                .child(
                    div()
                        .ml(px(10.))
                        .child(Icon::Clock.render(14., t.muted_foreground)),
                )
                .child(
                    div()
                        .meta_text()
                        .text_color(t.muted_foreground)
                        .child(format!("{time} ms")),
                );
        }
        let mut result = column()
            .gap(px(16.))
            .child(toolbar)
            .child(column().gap(px(6.)).child(heading).child(summary))
            .debug_selector(|| "go-output".into());
        if self.targets.is_empty() {
            result = result.child(
                div()
                    .border_t_1()
                    .border_color(t.border)
                    .py(px(20.))
                    .text_color(t.muted_foreground)
                    .child(format!(
                        "No {} found for {}.",
                        action.title.to_lowercase(),
                        file_name(path)
                    )),
            );
        } else {
            result = result.child(self.table(g, cx));
        }
        if let Some(command) = &self.command {
            let state = console.clone();
            let open = *state.read(cx);
            let toggle = Collapsible::new("console", "Output", open)
                .on_change(cx.listener(move |_, v: &bool, _, cx| {
                    state.update(cx, |visible, _| *visible = *v);
                    cx.notify();
                }))
                .render_compact_trigger(t)
                .debug_selector(|| "go-console-toggle".into());
            result = result.child(
                column()
                    .gap(px(6.))
                    .border_t_1()
                    .border_color(t.border)
                    .pt(px(8.))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(12.))
                            .child(toggle)
                            .child(
                                div()
                                    .font_family(FONT)
                                    .meta_text()
                                    .text_color(t.muted_foreground)
                                    .child(command.clone()),
                            ),
                    )
                    .when(open, |s| {
                        s.child(
                            CodeBlock::new("console-log", self.log(command))
                                .small(true)
                                .wrap(true)
                                .render(t)
                                .debug_selector(|| "go-console-log".into()),
                        )
                    }),
            );
        }
        result.into_any_element()
    }
}

fn status(text: Name, t: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .meta_text()
        .child(Icon::CheckCircle.render(15., t.chart[2]))
        .child(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{
        catalog,
        go::{CHECKOUT, RETRY_TEST, TYPES},
    };

    #[test]
    fn test_output_is_scoped_to_the_target() {
        let model = Inspector::new(catalog());
        let output = |path| {
            let run = Run::new(
                &model,
                path,
                Action::new("test", model.catalog().kind(path)),
            );
            run.log(run.command.as_deref().unwrap())
        };
        let individual = output(RETRY_TEST);
        let checkout = output(CHECKOUT);
        let shop = output(MODULE);
        for result in [&individual, &checkout, &shop] {
            assert!(result.contains("TestRetryDoesNotChargeTwice"));
            assert!(!result.contains("BenchmarkPlaceOrder"));
        }
        assert!(!individual.contains("TestGuestCheckout"));
        assert!(checkout.contains("TestGuestCheckout"));
        assert!(!checkout.contains("TestCartTotal"));
        assert!(shop.contains("TestCartTotal"));
        assert!(individual.contains("-run '^TestRetryDoesNotChargeTwice$' ./internal/checkout"));
    }

    #[test]
    fn all_go_actions_resolve_to_fixture_targets() {
        let model = Inspector::new(catalog());
        let catalog = model.catalog();
        for ty in TYPES {
            let path = catalog
                .entries
                .iter()
                .copied()
                .find(|&p| catalog.kind(p) == ty.schema.name)
                .unwrap();
            for &op in ty.operations {
                let run = Run::new(&model, path, Action::new(op, ty.schema.name));
                if let Some(command) = &run.command {
                    assert!(!run.targets.is_empty());
                    assert!(run.log(command).contains(command));
                } else {
                    assert!(matches!(op, "find_usages" | "implementations"));
                }
                assert!(run.targets.iter().all(|&p| catalog.entries.contains(&p)));
            }
        }
    }
}
