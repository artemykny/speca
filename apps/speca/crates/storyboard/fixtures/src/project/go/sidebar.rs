use super::{MODULE, Name, source, view::column};
use app::{
    WorkspaceScreen,
    entities::file_name,
    models::inspector::{Group, Inspector},
    views::{right_sidebar, window_layout::open_file},
};
use components::{Button, ButtonSize, ButtonVariant, CodeBlock, Icon, Item, UiText};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};

fn label(operation: Name, kind: Name) -> Name {
    match operation {
        "build" => "Build",
        "test" if kind == "Go test" => "Run test",
        "test" => "Run tests",
        "benchmark" => "Run benchmark",
        "example" => "Run example",
        "fuzz" => "Run fuzz test",
        "format" => "Format",
        "implementations" => "Implementations",
        "find_usages" => "Find usages",
        _ => unreachable!(),
    }
}

fn output(model: &Inspector, path: Name, operation: Name) -> String {
    let catalog = model.catalog();
    let name = file_name(path);
    let target = if path == MODULE {
        "./...".to_owned()
    } else {
        format!(".{}", &path[MODULE.len()..])
    };
    match operation {
        "build" => format!("$ go build {target}\nBuild succeeded"),
        "format" => format!("$ gofmt -w {name}\nFormatted {name}"),
        "benchmark" => {
            format!("$ go test -run '^$' -bench '^{name}$'\n{name}    1000000    1140 ns/op\nPASS")
        }
        "example" => format!("$ go test -run '^{name}$'\n{name}    PASS"),
        "fuzz" => {
            format!(
                "$ go test -run '^$' -fuzz '^{name}$' -fuzztime 1s\n{name}    PASS    4280 executions"
            )
        }
        "test" if catalog.kind(path) == "Go test" => format!(
            "$ go test -run '^{name}$' -v\n=== RUN   {name}\n--- PASS: {name} (0.00s)\nPASS"
        ),
        "test" => {
            let mut lines = vec![format!("$ go test -v {target}")];
            for &p in catalog.entries {
                if p.strip_prefix(path).is_some_and(|s| s.starts_with('/'))
                    && matches!(
                        catalog.kind(catalog.key(p)),
                        "Go test" | "Go example" | "Go fuzz test"
                    )
                {
                    lines.push(format!("--- PASS: {} (0.00s)", file_name(p)));
                }
            }
            lines.push("PASS".into());
            lines.join("\n")
        }
        _ => unreachable!(),
    }
}

fn implements(model: &Inspector, candidate: Name, interface: Name) -> bool {
    let catalog = model.catalog();
    if catalog.kind(candidate) != "Go struct" {
        return false;
    }
    let package = catalog.parent(source::file(candidate));
    let methods = model
        .value(interface, Group::Content, "Methods")
        .unwrap()
        .as_array()
        .unwrap();
    methods.iter().all(|method| {
        let name = format!(
            "{}.{}",
            file_name(candidate),
            method["Name"].as_str().unwrap()
        );
        catalog.entries.iter().any(|&item| {
            file_name(item) == name
                && catalog.kind(item) == "Go method"
                && catalog.parent(source::file(item)) == package
        })
    })
}

fn section(
    label: Name,
    entries: &[Name],
    g: &WorkspaceScreen,
    cx: &Context<WorkspaceScreen>,
) -> gpui::Stateful<gpui::Div> {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let items = column()
        .when(entries.is_empty(), |s| {
            s.child(
                div()
                    .pl(px(22.))
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .child("None"),
            )
        })
        .children(entries.iter().map(|&path| {
            let (icon, tint) = catalog.icon(catalog.kind(catalog.key(path)), t);
            let name = file_name(path);
            let action = if label == "Methods" {
                name.rsplit('.').next().unwrap()
            } else {
                name
            };
            Item::compact(action, icon, tint)
                .action(Icon::ArrowSquareOut.render(12., t.muted_foreground))
                .render_selectable(path, false, t)
                .aria_label(format!("Open {name}"))
                .pl(px(19.))
                .debug_selector(move || format!("go-link-{label}-{path}"))
                .on_click(cx.listener(move |g, _, _, cx| open_file(g, path, cx)))
        }));
    right_sidebar::section(g, label, items, cx)
        .debug_selector(move || format!("go-section-{label}"))
}

pub(super) fn render(
    g: &WorkspaceScreen,
    path: Name,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    let t = g.theme;
    let catalog = &g.sidebar.catalog;
    let kind = catalog.kind(path);
    let ty = catalog.custom_type(kind).unwrap();
    let operation = window.use_keyed_state("go-operation", cx, |_, _| None::<Name>);
    let active = *operation.read(cx);

    let copy = if matches!(kind, "Go module" | "Go package") {
        None
    } else {
        let text = source::source(g.session().inspector.read(cx), source::file(path));
        Some(
            Button::copy(
                "copy-go",
                "Copy source",
                text[source::range(path, text)].to_owned(),
                window,
                cx,
            )
            .render(t)
            .debug_selector(|| "go-copy".into()),
        )
    };
    let actions = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .pl(px(18.))
        .py(px(2.))
        .children(ty.operations.iter().map(|&op| {
            let state = operation.clone();
            Button::new(op, label(op, kind))
                .variant(if active == Some(op) {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |_, _, _, cx| {
                    state.update(cx, |value, _| *value = (*value != Some(op)).then_some(op));
                    cx.notify();
                }))
                .render(t)
                .debug_selector(move || format!("go-operation-{op}"))
        }))
        .children(copy);
    let model = g.session().inspector.read(cx);
    let details = model.details(path, true);
    let uses = details
        .used_by
        .iter()
        .filter_map(|(doc, _)| catalog.path(doc.name))
        .filter(|&p| catalog.parent(p) != Some(path))
        .collect::<Vec<_>>();
    let output = active.map(|op| match op {
        "find_usages" => section("Usages", &uses, g, cx).into_any_element(),
        "implementations" => {
            let implementations = uses
                .iter()
                .copied()
                .filter(|&p| implements(model, p, path))
                .collect::<Vec<_>>();
            section("Implementations", &implementations, g, cx).into_any_element()
        }
        _ => CodeBlock::new("go-output", output(model, path, op))
            .title("Simulated output")
            .small(true)
            .render(t)
            .debug_selector(|| "go-output".into())
            .max_h(px(185.))
            .into_any_element(),
    });

    let mut body = column()
        .gap(px(6.))
        .child(right_sidebar::section(g, "Actions", actions, cx))
        .children(output);
    if matches!(kind, "Go struct" | "Go type") {
        let methods = uses
            .iter()
            .copied()
            .filter(|&p| {
                catalog.kind(p) == "Go method"
                    && file_name(p)
                        .split_once('.')
                        .is_some_and(|(receiver, _)| receiver == file_name(path))
            })
            .collect::<Vec<_>>();
        let interfaces = catalog
            .entries
            .iter()
            .copied()
            .filter(|&p| catalog.kind(p) == "Go interface" && implements(model, path, p))
            .collect::<Vec<_>>();
        if !methods.is_empty() {
            body = body.child(section("Methods", &methods, g, cx));
        }
        if !interfaces.is_empty() {
            body = body.child(section("Implements", &interfaces, g, cx));
        }
    }
    if kind == "Go method" {
        let receiver = details
            .depends_on
            .iter()
            .filter_map(|(doc, _)| catalog.path(doc.name))
            .find(|&p| {
                matches!(catalog.kind(p), "Go struct" | "Go type")
                    && file_name(path)
                        .split_once('.')
                        .is_some_and(|(name, _)| file_name(p) == name)
            });
        if let Some(path) = receiver {
            body = body.child(section("Receiver", &[path], g, cx));
        }
    }
    body.debug_selector(|| "go-sidebar".into())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{
        catalog,
        go::{CHECKOUT, RETRY_TEST},
    };

    #[test]
    fn test_output_is_scoped_to_the_target() {
        let model = Inspector::new(catalog());
        let individual = output(&model, RETRY_TEST, "test");
        let checkout = output(&model, CHECKOUT, "test");
        let shop = output(&model, MODULE, "test");
        for result in [&individual, &checkout, &shop] {
            assert!(result.contains("TestRetryDoesNotChargeTwice"));
            assert!(!result.contains("BenchmarkPlaceOrder"));
        }
        assert!(!individual.contains("TestGuestCheckout"));
        assert!(checkout.contains("TestGuestCheckout"));
        assert!(!checkout.contains("TestCartTotal"));
        assert!(shop.contains("TestCartTotal"));
    }
}
