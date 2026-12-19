//! Render previews or fingerprint the catalog offscreen. The same harness
//! runs against the committed stories and the working tree.
#![cfg(not(test))]
#![allow(dead_code)]

#[path = "../src/catalog.rs"]
mod catalog;
#[path = "../src/stage.rs"]
mod stage;
#[path = "../src/stories/mod.rs"]
mod stories;

use anyhow::{Context as _, Result};
use catalog::{Control, StoryState};
use components::Theme;
use gpui::{Context, HeadlessAppContext, Window, WindowHandle, div, prelude::*, px, size};
use image::{GenericImage, GenericImageView, ImageFormat, RgbaImage, imageops};
use serde_json::Value;
use std::{
    collections::HashMap,
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    sync::{Arc, OnceLock},
};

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

fn headless_context() -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_platform::current_platform(true).text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    cx.update(|cx| components::load_fonts(cx));
    cx
}

fn catalog_hashes() -> Result<HashMap<String, u64>> {
    let mut cx = headless_context();
    let viewport = size(px(820.), px(560.));
    let window = cx.open_window(viewport, |_, cx| {
        cx.new(|_| Gallery {
            story: StoryState::new(stories::DEFAULT, 0),
            theme: Theme::light(),
            grid: false,
            width: viewport.width.into(),
            height: viewport.height.into(),
        })
    })?;
    cx.simulate_window_scale_factor_change(window.into(), 1.);
    let mut hashes = HashMap::new();
    for definition in stories::STORIES {
        let mut hash = DefaultHasher::new();
        definition.cases.hash(&mut hash);
        for case in 0..definition.cases.len().max(1) {
            for theme in [Theme::light(), Theme::dark()] {
                window.update(&mut cx, |gallery, _, cx| {
                    gallery.story = StoryState::new(definition, case);
                    gallery.theme = theme;
                    cx.notify();
                })?;
                cx.run_until_parked();
                hash.write(cx.capture_screenshot(window.into())?.as_raw());
            }
        }
        hashes.insert(definition.name.to_owned(), hash.finish());
    }
    Ok(hashes)
}

fn number(params: &Value, name: &str) -> Result<f32> {
    params[name]
        .as_f64()
        .map(|n| n as f32)
        .context("Invalid dimensions")
}

fn preview(params: &'static Value) -> Result<Option<Gallery>> {
    let Some(definition) = stories::STORIES.iter().find(|s| s.name == params["story"]) else {
        return Ok(None);
    };
    let case = match params["case"].as_str() {
        Some(name) => {
            let Some(index) = definition.cases.iter().position(|&s| s == name) else {
                return Ok(None);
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
            story.set(key, value.as_u64().context("Invalid state")? as usize);
        }
    }
    Ok(Some(Gallery {
        story,
        theme: if params["dark"] == true {
            Theme::dark()
        } else {
            Theme::light()
        },
        grid: params["grid"] == true,
        width: number(params, "width")?,
        height: number(params, "height")?,
    }))
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let params: Value = serde_json::from_str(&args.next().context("Missing preview settings")?)?;
    let output = args.next().context("Missing output path")?;
    if params["catalog"] == true {
        fs::write(output, serde_json::to_vec(&catalog_hashes()?)?)?;
        return Ok(());
    }

    // StoryState borrows its static keys from this invocation's input.
    static REQUESTS: OnceLock<Vec<Value>> = OnceLock::new();
    let output = Path::new(&output);
    let batch = params["batch"].is_string();
    let requests = if let Some(path) = params["batch"].as_str() {
        fs::create_dir_all(output)?;
        serde_json::from_slice(&fs::read(path)?)?
    } else {
        vec![params]
    };
    let mut cx = headless_context();
    let mut window: Option<WindowHandle<Gallery>> = None;
    for (index, params) in REQUESTS.get_or_init(|| requests).iter().enumerate() {
        let file = if batch {
            output.join(format!("{index}.tmp"))
        } else {
            output.to_owned()
        };
        if let Some(gallery) = preview(params)? {
            // The viewport and display scale are constant across a batch. Stage sizes vary.
            let scale = number(params, "scale")?;
            let stage = size(px(gallery.width), px(gallery.height)).to_device_pixels(scale);
            let handle = if let Some(handle) = window {
                handle.update(&mut cx, |current, _, cx| {
                    *current = gallery;
                    cx.notify();
                })?;
                cx.run_until_parked();
                handle
            } else {
                let viewport = size(
                    px(number(params, "window_width")?),
                    px(number(params, "window_height")?),
                );
                let handle = cx.open_window(viewport, |_, cx| cx.new(|_| gallery))?;
                window = Some(handle);
                handle
            };
            // Repeat the initial resize pass so scroll controls see the measured layout.
            cx.simulate_window_scale_factor_change(handle.into(), scale);
            cx.run_until_parked();
            let frame = cx.capture_screenshot(handle.into())?;
            if batch {
                let area =
                    imageops::crop_imm(&frame, 0, 0, stage.width.0 as u32, stage.height.0 as u32);
                let mut cropped = RgbaImage::new(area.width(), area.height());
                cropped.copy_from(&*area, 0, 0)?;
                cropped.save_with_format(&file, ImageFormat::Qoi)?;
            } else {
                fs::write(&file, frame.as_raw())?;
            }
        } else {
            fs::write(&file, [])?;
        }
        if batch {
            fs::rename(&file, file.with_extension("qoi"))?;
        }
    }
    Ok(())
}
