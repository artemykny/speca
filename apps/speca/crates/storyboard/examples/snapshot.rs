//! Render a single preview offscreen. This also runs against the committed
//! catalog, stories and components, independently of the running gallery.
#![cfg(not(test))]
#![allow(dead_code)]

#[path = "../src/catalog.rs"]
mod catalog;
#[path = "../src/stage.rs"]
mod stage;
#[path = "../src/stories/mod.rs"]
mod stories;

use catalog::{Control, StoryState};
use components::Theme;
use gpui::{Context, HeadlessAppContext, Window, div, prelude::*, px, size};
use serde_json::Value;
use std::{env, error::Error, sync::Arc};

struct Gallery {
    story: StoryState,
    theme: Theme,
    grid: bool,
    width: f32,
    height: f32,
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(self.width))
            .h(px(self.height))
            .bg(self.theme.background)
            .text_color(self.theme.foreground)
            .text_size(px(14.))
            .line_height(px(20.))
            .child(self.stage(window, cx))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let params: Value = serde_json::from_str(&args.next().ok_or("Missing preview settings")?)?;
    let output = args.next().ok_or("Missing output path")?;
    let Some(definition) = stories::STORIES.iter().find(|s| s.name == params["story"]) else {
        return Ok(std::fs::write(output, [])?);
    };
    let case = match params["case"].as_str() {
        Some(name) => {
            let Some(index) = definition.cases.iter().position(|&s| s == name) else {
                return Ok(std::fs::write(output, [])?);
            };
            index
        }
        None => 0,
    };
    let mut story = StoryState::new(definition, case);
    for control in definition.controls {
        match *control {
            Control::Choice(name, options, _) => {
                if let Some(index) = options.iter().position(|&s| s == params["controls"][name]) {
                    story.set(name, index);
                }
            }
            Control::Toggle(name, _) => {
                if let Some(on) = params["controls"][name].as_bool() {
                    story.set(name, on.into());
                }
            }
        }
    }
    if let Some(values) = params["values"].as_object() {
        for (key, value) in values {
            // State keys live for the lifetime of this single-frame process.
            story.set(
                key.clone().leak(),
                value.as_u64().ok_or("Invalid state")? as usize,
            );
        }
    }
    let number = |name: &str| {
        params[name]
            .as_f64()
            .map(|n| n as f32)
            .ok_or("Invalid dimensions")
    };
    let gallery = Gallery {
        story,
        theme: if params["dark"] == true {
            Theme::dark()
        } else {
            Theme::light()
        },
        grid: params["grid"] == true,
        width: number("width")?,
        height: number("height")?,
    };
    let mut cx = HeadlessAppContext::with_platform(
        gpui_platform::current_platform(true).text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    cx.update(|cx| components::load_fonts(cx));
    // Keep responsive breakpoints tied to the real window, even with the sidebar open.
    let viewport = size(px(number("window_width")?), px(number("window_height")?));
    let window = cx.open_window(viewport, |_, cx| cx.new(|_| gallery))?;
    cx.simulate_window_scale_factor_change(window.into(), number("scale")?);
    cx.run_until_parked();
    std::fs::write(output, cx.capture_screenshot(window.into())?.into_raw())?;
    Ok(())
}
