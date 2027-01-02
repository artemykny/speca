//! Report visual differences for the Changed filter. The interactive comparison
//! renders the same two revisions directly in the Storyboard window.

use crate::{Baseline, Catalog, Gallery};
use anyhow::{Context as _, Result, ensure};
use gpui::{AnyView, Context, HeadlessAppContext, Pixels, Size, Window, div, prelude::*, px, size};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    env,
    sync::Arc,
};

// Responsive stories can depend on both the full window and their stage within it.
#[derive(Default)]
struct Preview {
    size: Size<Pixels>,
    view: Option<AnyView>,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(self.size.width)
            .h(self.size.height)
            .overflow_hidden()
            .children(self.view.clone())
    }
}

fn scan<C: Catalog>(
    cx: &mut HeadlessAppContext,
    viewport: Size<Pixels>,
    scale: f32,
    themes: &[bool],
    grid: bool,
    stages: &HashMap<String, Vec<[f32; 2]>>,
    changed: &mut HashSet<&'static str>,
) -> Result<()> {
    let window = cx.open_window(viewport, |_, cx| cx.new(|_| Preview::default()))?;
    cx.simulate_window_scale_factor_change(window.into(), scale);
    'stories: for story in C::STORIES {
        if changed.contains(story.name) {
            continue;
        }
        let section = story.section.name();
        if C::Before::modes(section, story.name) != Some(story.modes()) {
            changed.insert(story.name);
            continue;
        }
        for case in 0..story.cases.len().max(1) {
            let stage = stages
                .get(story.name)
                .and_then(|sizes| sizes.get(case))
                .map_or(viewport, |&[w, h]| size(px(w), px(h)));
            for &structure in story.modes() {
                for &dark in themes {
                    let before = cx.update(|cx| {
                        C::Before::open(
                            section,
                            story.name,
                            story.cases.get(case).copied(),
                            dark,
                            grid,
                            structure,
                            cx,
                        )
                    });
                    let Some(before) = before.filter(|g| g.cases() == story.cases) else {
                        changed.insert(story.name);
                        continue 'stories;
                    };
                    let before = cx.new(|_| before);
                    let after = cx.new(|cx| {
                        let mut gallery = Gallery::<C>::for_story(story, case, dark, cx);
                        gallery.structure = structure;
                        gallery.grid = grid;
                        gallery
                    });
                    let mut capture = |view| {
                        window.update(cx, |preview, _, cx| {
                            preview.size = stage;
                            preview.view = Some(view);
                            cx.notify();
                        })?;
                        cx.run_until_parked();
                        // Scroll controls need another layout with their measured bounds.
                        cx.simulate_window_scale_factor_change(window.into(), scale);
                        cx.run_until_parked();
                        cx.capture_screenshot(window.into())
                    };
                    if capture(before.into())? != capture(after.into())? {
                        changed.insert(story.name);
                        continue 'stories;
                    }
                }
            }
        }
    }
    Ok(())
}

pub(super) fn run<C: Catalog>() -> Result<()> {
    ensure!(
        C::PROJECT.and_then(|p| p.commit).is_some(),
        "Cannot find the committed catalog."
    );
    let mut settings: Value =
        serde_json::from_str(&env::args().nth(2).context("Missing scan settings")?)?;
    let [width, height]: [f32; 2] = serde_json::from_value(settings["viewport"].take())?;
    let mut cx = HeadlessAppContext::with_platform(
        gpui_platform::current_platform(true).text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    cx.update(|cx| C::init(cx));
    let mut changed = HashSet::new();
    scan::<C>(
        &mut cx,
        size(px(820.), px(560.)),
        1.,
        &[false, true],
        false,
        &HashMap::new(),
        &mut changed,
    )?;
    scan::<C>(
        &mut cx,
        size(px(width), px(height)),
        serde_json::from_value(settings["scale"].take())?,
        &[settings["dark"] == true],
        settings["grid"] == true,
        &serde_json::from_value(settings["stages"].take())?,
        &mut changed,
    )?;
    println!("{}", serde_json::to_string(&changed)?);
    Ok(())
}
