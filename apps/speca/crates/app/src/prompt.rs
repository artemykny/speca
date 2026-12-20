use crate::{WorkspaceScreen, models::chat::Request};
use gpui::{App, Context, Task};
use std::time::Duration;

#[derive(Default)]
pub struct ChatConfig {
    pub models: &'static [&'static str],
    pub efforts: &'static [&'static str],
    pub default_effort: usize,
}

pub trait ChatClient {
    fn config(&self) -> ChatConfig;

    /// Capture the request's workspace context now, even when the request will be queued.
    fn prepare(
        &self,
        request: &Request,
        screen: &WorkspaceScreen,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Box<dyn ResponseStream>;
}

pub enum Update {
    Working,
    Chunk(String),
    Complete(String),
}

pub trait ResponseStream {
    /// Start or continue the reply. Dropping this task pauses delivery.
    /// On resume, `received` is the number of bytes already displayed.
    fn next(
        &mut self,
        elapsed: Duration,
        received: usize,
        cx: &App,
    ) -> Task<Result<Update, String>>;
}
