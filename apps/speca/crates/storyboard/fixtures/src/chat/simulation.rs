use super::{EFFORTS, MODELS};
use app::{
    WorkspaceScreen,
    entities::file_name,
    models::{
        chat::{Query, Request},
        fields::{self, Kind},
        inspector::{Inspector, refresh::Check},
    },
    views::{
        agentic_chat::{ChatClient, ChatConfig, ResponseStream, Update},
        entity_view::plain_text,
    },
};
use gpui::{App, Context, Task};
use serde_json::Value;
use std::{rc::Rc, time::Duration};

pub(super) fn agent_summary(
    g: &WorkspaceScreen,
    path: &'static str,
    cx: &mut Context<WorkspaceScreen>,
) -> String {
    let name = file_name(path);
    let data = &g.session().inspector;
    if g.session().navigation.read(cx).review_path() == Some(path)
        && let Some((result, blocked)) = data.read(cx).refresh_result(g.sidebar.catalog.key(path))
    {
        let mut lines = vec![result.summary.as_str()];
        lines.extend(blocked);
        lines.extend(result.checks.iter().map(|check| match check {
            Check::Passed(text) | Check::Unfinished(text) => text.as_str(),
        }));
        return lines.join("\n\n");
    }
    let fields = fields::values(g.sidebar.catalog.key(path), data.read(cx));
    let mut lines = Vec::new();
    for (field, value) in fields {
        if let (Kind::Markdown, Some(Value::String(text))) = (field.kind, value)
            && !text.trim().is_empty()
        {
            let paragraph = text.trim().split("\n\n").next().unwrap_or_default();
            lines.push(plain_text(paragraph));
        }
    }
    if lines.is_empty() {
        return format!("{name} has no brief or content to summarize.");
    }
    lines.join("\n\n")
}

pub(crate) fn dependency_summary(inspector: &Inspector, name: &'static str) -> String {
    let details = inspector.details(name, true);
    let name = file_name(name);
    let names: Vec<_> = details
        .depends_on
        .iter()
        .map(|(doc, _)| file_name(doc.name))
        .collect();
    let mut summary = match names.as_slice() {
        [] => format!("{name} has no dependencies."),
        [only] => format!("{name} depends on {only}."),
        [first, second] => format!("{name} depends on {first} and {second}."),
        [rest @ .., last] => format!("{name} depends on {}, and {last}.", rest.join(", ")),
    };
    if let Some(reason) = details.outdated_reason {
        summary.push_str("\n\n");
        summary.push_str(&reason);
    }
    summary
}

struct Client;

pub(crate) fn client() -> Rc<dyn ChatClient> {
    Rc::new(Client)
}

impl ChatClient for Client {
    fn config(&self) -> ChatConfig {
        ChatConfig {
            models: &MODELS,
            efforts: &EFFORTS,
            default_effort: 1,
        }
    }

    fn prepare(
        &self,
        request: &Request,
        screen: &WorkspaceScreen,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Box<dyn ResponseStream> {
        let response = match request.entity {
            Some(path) => match request.query {
                Query::Message | Query::Summary => agent_summary(screen, path, cx),
                Query::Dependencies => dependency_summary(
                    screen.session().inspector.read(cx),
                    screen.sidebar.catalog.key(path),
                ),
            },
            None => "Select an entity in the workspace so I can read its brief and content.".into(),
        };
        Box::new(Reply {
            response,
            wait: Duration::from_secs(request.effort as u64 + 2),
            interval: Duration::from_millis(if request.effort == 0 { 20 } else { 45 }),
        })
    }
}

struct Reply {
    response: String,
    wait: Duration,
    interval: Duration,
}

pub(super) fn reply(response: String, wait: Duration) -> Box<dyn ResponseStream> {
    Box::new(Reply {
        response,
        wait,
        interval: Duration::from_millis(45),
    })
}

impl ResponseStream for Reply {
    fn next(
        &mut self,
        elapsed: Duration,
        received: usize,
        cx: &App,
    ) -> Task<Result<Update, String>> {
        let (delay, update) = if elapsed < self.wait {
            (Duration::from_secs(1), Update::Working)
        } else {
            let rest = &self.response[received..];
            let update = match rest.char_indices().nth(24) {
                Some((end, _)) => Update::Chunk(rest[..end].to_owned()),
                None => Update::Complete(rest.to_owned()),
            };
            (self.interval, update)
        };
        cx.spawn(async move |cx| {
            cx.background_executor().timer(delay).await;
            Ok(update)
        })
    }
}
