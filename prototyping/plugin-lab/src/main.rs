mod document;
mod runtime;
#[cfg(test)]
mod tests;
mod ui;

use std::{collections::VecDeque, sync::Arc};

use anyhow::{Context as _, Result};
use document::Document;
use gpui::{
    App, AppContext, Application, Bounds, Context, PlatformTextSystem, QuitMode, TitlebarOptions,
    WindowBounds, WindowOptions, px, size,
};
use protocol::PlatePluginCaller as _;
use runtime::{Guest, Language};

const LANGUAGES: [Language; 2] = [Language::Rust, Language::JavaScript];

enum Slot {
    Loading,
    Loaded(Guest),
    Failed(String),
}

struct Entry {
    revision: u32,
    source: &'static str,
    message: String,
}

struct Lab {
    text: Arc<dyn PlatformTextSystem>,
    doc: Document,
    slots: [Slot; 2],
    log: VecDeque<Entry>,
    pending: VecDeque<(usize, String)>,
    busy: bool,
    operations_open: bool,
}

impl Lab {
    fn new(text: Arc<dyn PlatformTextSystem>, cx: &mut Context<Self>) -> Self {
        let mut lab = Self {
            text,
            doc: Document::default(),
            slots: [Slot::Loading, Slot::Loading],
            log: VecDeque::new(),
            pending: VecDeque::new(),
            busy: false,
            operations_open: false,
        };
        lab.reload(cx);
        lab
    }

    fn record(&mut self, source: &'static str, message: impl Into<String>, cx: &mut Context<Self>) {
        self.log.push_front(Entry {
            revision: self.doc.revision,
            source,
            message: message.into(),
        });
        self.log.truncate(3);
        cx.notify();
    }

    fn loading(&self) -> bool {
        self.slots.iter().any(|slot| matches!(slot, Slot::Loading))
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.slots = [Slot::Loading, Slot::Loading];
        self.record("Host", "Loading WebAssembly components…", cx);
        for (index, language) in LANGUAGES.into_iter().enumerate() {
            let load = language.load(self.text.clone(), cx);
            let plate = self.doc.plate.clone();
            cx.spawn(async move |this, cx| {
                let result: Result<Guest> = async {
                    let guest = load.await?;
                    cx.update(|cx| guest.mount(plate, cx)).await?;
                    Ok(guest)
                }
                .await;
                this.update(cx, |lab, cx| {
                    let source = language.name();
                    lab.slots[index] = match result {
                        Ok(guest) => {
                            cx.subscribe(&guest.input, move |lab, _, operation, cx| {
                                lab.enqueue(index, operation.clone(), cx);
                            })
                            .detach();
                            // Another plugin may have edited the document while this one loaded.
                            guest.api.changed(lab.doc.plate.clone(), cx);
                            lab.record(
                                source,
                                format!(
                                    "{} loaded · {} operations",
                                    guest.info.title,
                                    guest.info.operations.len()
                                ),
                                cx,
                            );
                            Slot::Loaded(guest)
                        }
                        Err(error) => {
                            lab.record(source, "Load failed", cx);
                            Slot::Failed(format!("{error:#}"))
                        }
                    };
                })
                .ok();
            })
            .detach();
        }
    }

    // Serialize edits across both workers so rapid clicks see the last accepted revision.
    fn enqueue(&mut self, index: usize, operation: String, cx: &mut Context<Self>) {
        let Slot::Loaded(guest) = &self.slots[index] else {
            return;
        };
        if !guest.info.operations.contains(&operation) {
            self.record(
                LANGUAGES[index].name(),
                format!("Unknown operation {operation}"),
                cx,
            );
            return;
        }
        self.pending.push_back((index, operation));
        if !self.busy {
            self.run_next(cx);
        }
    }

    fn run_next(&mut self, cx: &mut Context<Self>) {
        let Some((index, op)) = self.pending.pop_front() else {
            self.busy = false;
            cx.notify();
            return;
        };
        let Slot::Loaded(guest) = &self.slots[index] else {
            return;
        };
        self.busy = true;
        cx.notify();
        let reply = guest.api.edit(self.doc.plate.clone(), op.clone(), cx);
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            this.update(cx, |lab, cx| {
                let source = LANGUAGES[index].name();
                match result
                    .and_then(|plate| plate.context("Operation rejected"))
                    .and_then(|plate| lab.doc.apply(plate))
                {
                    Ok(true) => lab.publish(source, &op, cx),
                    Ok(false) => lab.record(source, format!("{op} · unchanged"), cx),
                    Err(error) => lab.record(source, format!("{op} · {error}"), cx),
                }
                lab.run_next(cx);
            })
            .ok();
        })
        .detach();
    }

    fn publish(&mut self, source: &'static str, operation: &str, cx: &mut Context<Self>) {
        let plate = &self.doc.plate;
        for slot in &self.slots {
            if let Slot::Loaded(guest) = slot {
                guest.api.changed(plate.clone(), cx);
            }
        }
        self.record(
            source,
            format!(
                "{operation}    ·    {} × {} × {} mm    ·    {:?}",
                plate.width, plate.depth, plate.thickness, plate.finish
            ),
            cx,
        );
    }
}

fn main() {
    let platform = gpui_platform::current_platform(false);
    let text = platform.text_system();
    Application::with_platform(platform)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1040.), px(750.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(810.), px(690.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Speca · Plugin lab".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, move |_, cx| cx.new(|cx| Lab::new(text, cx)))
                .expect("open plugin lab");
            cx.activate(true);
        });
}
