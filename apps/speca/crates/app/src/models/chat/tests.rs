use super::*;
use gpui::{App, Task};

struct Pending;

impl ResponseStream for Pending {
    fn next(&mut self, _: Duration, _: usize, _: &App) -> Task<Result<Update, String>> {
        unreachable!("this test supplies updates directly")
    }
}

#[test]
fn stopped_stream_keeps_its_place_and_queued_context() {
    let mut conversation = Conversation::new("Review".into());
    conversation.send(Run::new(Request::default(), Box::new(Pending)));
    conversation.send(Run::new(
        Request {
            prompt: "What changed?".into(),
            entity: Some("document.md"),
            ..Request::default()
        },
        Box::new(Pending),
    ));
    let run = &mut conversation.runs[0];
    run.apply(Action::Receive(
        Update::Chunk("Review 🌍".into()),
        Duration::from_secs(3),
    ));
    run.apply(Action::Stop);
    assert!(!conversation.complete());
    conversation.send_queued();
    assert_eq!(conversation.queue.len(), 1);
    let run = &mut conversation.runs[0];
    run.apply(Action::Receive(
        Update::Complete("ignored".into()),
        Duration::from_secs(8),
    ));
    assert_eq!(run.output(), "Review 🌍");
    run.apply(Action::Resume);
    run.apply(Action::Receive(
        Update::Complete(" — 東京".into()),
        Duration::from_secs(1),
    ));
    assert_eq!(run.output(), "Review 🌍 — 東京");
    assert_eq!(run.elapsed, Duration::from_secs(4));
    assert_eq!(run.phase, Phase::Complete);
    assert!(!conversation.complete());
    conversation.send_queued();
    assert!(conversation.queue.is_empty());
    assert_eq!(conversation.runs[1].request.entity, Some("document.md"));
}
