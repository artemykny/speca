use crate::{
    Gallery,
    catalog::{Control, StoryState},
};
use anyhow::{Context, Result, ensure};
use gpui::{Bounds, Pixels, RenderImage, Size, Window};
use image::{Frame, RgbaImage};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
    process::Command,
    sync::Arc,
};
use tempfile::TempDir;

// Only watch files that can affect the rendered stories. In particular,
// generated images and Cargo output must not trigger another comparison.
pub(super) fn revision() -> (String, u64) {
    use std::hash::{DefaultHasher, Hash, Hasher};
    fn visit(path: &Path, hash: &mut DefaultHasher) {
        if let Ok(entries) = path.read_dir() {
            let mut entries = entries.flatten().collect::<Vec<_>>();
            entries.sort_unstable_by_key(|e| e.file_name());
            for entry in entries {
                if let Ok(kind) = entry.file_type() {
                    entry.file_name().hash(hash);
                    if kind.is_dir() {
                        visit(&entry.path(), hash);
                    } else if kind.is_file() {
                        entry.metadata().and_then(|m| m.modified()).ok().hash(hash);
                    }
                }
            }
        }
    }
    let mut hash = DefaultHasher::new();
    for dir in ["crates/components", "crates/storyboard"] {
        visit(&workspace().join(dir), &mut hash);
    }
    for path in ["Cargo.toml", "Cargo.lock"] {
        fs::metadata(workspace().join(path))
            .and_then(|m| m.modified())
            .ok()
            .hash(&mut hash);
    }
    let head = run(Command::new("git")
        .current_dir(workspace())
        .args(["rev-parse", "HEAD"]))
    .unwrap_or_default();
    (head, hash.finish())
}

pub(super) fn workspace() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
}

#[derive(Clone, PartialEq)]
pub(super) struct Settings {
    size: Size<Pixels>,
    scale: f32,
    viewport: Size<Pixels>,
    params: Value,
}

impl Settings {
    pub fn new(gallery: &Gallery, window: &Window) -> Self {
        Self::for_story(
            gallery,
            window,
            &gallery.story,
            gallery.stage_bounds.get().size,
        )
    }

    pub fn startup(gallery: &Gallery, window: &Window) -> Vec<Self> {
        let mut requests = vec![Self::new(gallery, window)];
        for (story, size) in gallery.stage_sizes(window) {
            let settings = Self::for_story(gallery, window, &story, size);
            if settings != requests[0] {
                requests.push(settings);
            }
        }
        requests
    }

    fn for_story(
        gallery: &Gallery,
        window: &Window,
        story: &StoryState,
        size: Size<Pixels>,
    ) -> Self {
        let viewport = window.viewport_size();
        let scale = window.scale_factor();
        let mut controls = json!({});
        let mut values = story.values.clone();
        for control in story.definition.controls {
            let key = match *control {
                Control::Choice(key, options, _) => {
                    controls[key] = json!(options.get(story.value(key)));
                    key
                }
                Control::Toggle(key, _) => {
                    controls[key] = json!(story.enabled(key));
                    key
                }
            };
            values.remove(key);
        }
        let params = json!({
            "story": story.definition.name, "case": story.definition.cases.get(story.case),
            "controls": controls, "values": values, "dark": gallery.theme.dark, "grid": gallery.grid,
            "width": f32::from(size.width), "height": f32::from(size.height),
            "window_width": f32::from(viewport.width), "window_height": f32::from(viewport.height),
            "scale": scale,
        });
        Self {
            size,
            scale,
            viewport,
            params,
        }
    }

    fn render(&self, root: &Path, before: bool) -> Result<Option<Arc<RenderImage>>> {
        let output = tempfile::NamedTempFile::new()?;
        render_snapshot(root, output.path(), before, &self.params)?;
        let pixels = fs::read(output.path())?;
        if pixels.is_empty() {
            return Ok(None);
        }
        let size = self.viewport.to_device_pixels(self.scale);
        let frame = RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, pixels)
            .context("Invalid preview dimensions")?;
        Ok(Some(to_render_image(crop(
            &frame,
            Bounds::new(Default::default(), self.size),
            self.scale,
        ))))
    }
}

// A missing Before can mean either a new case or an unfinished render.
#[derive(Default)]
pub(super) struct Frames {
    before: Option<Option<Arc<RenderImage>>>,
    after: Option<Arc<RenderImage>>,
}

impl Frames {
    pub fn complete(&self) -> bool {
        self.before.is_some() && self.after.is_some()
    }

    pub fn finish(self, settings: &Settings, baseline: &Baseline) -> Result<Comparison> {
        let commit = baseline.head[..7].to_owned();
        let before = match self.before {
            Some(frame) => frame,
            None => settings
                .render(baseline.source.path(), true)
                .with_context(|| format!("Cannot render Before at {commit}"))?,
        };
        let after = match self.after {
            Some(frame) => frame,
            None => settings
                .render(workspace(), false)
                .context("Cannot render After from the working tree")?
                .context("This story or case no longer exists in the working tree.")?,
        };
        let identical = before
            .as_ref()
            .is_some_and(|image| image.as_bytes(0) == after.as_bytes(0));
        Ok(Comparison {
            commit,
            before,
            after,
            identical,
        })
    }
}

// Run one process per revision for a catalog scan, or one for a single preview.
fn render_snapshot(root: &Path, output: &Path, before: bool, params: &Value) -> Result<()> {
    let binary = Path::new(env!("CARGO"));
    let mut cargo = Command::new(binary);
    // A macOS app opened from Finder may not inherit the shell's Rust PATH.
    let rustc = binary.with_file_name(format!("rustc{}", std::env::consts::EXE_SUFFIX));
    if rustc.is_file() {
        cargo.env("RUSTC", rustc);
    }
    cargo
        .current_dir(root)
        .args([
            "run",
            "--quiet",
            "--offline",
            "--locked",
            "-p",
            "storyboard",
        ])
        .arg("--target-dir")
        .arg(workspace().join("target"));
    if before {
        // Share registry dependencies but give the committed local crates
        // separate Cargo fingerprints from the working tree.
        cargo.args([
            "--config",
            "profile.dev.package.components.debug=0",
            "--config",
            "profile.dev.package.storyboard.debug=0",
            "--features",
            "gpui_platform/test-support",
            "--example",
            "before",
        ]);
    } else {
        cargo.args(["--example", "snapshot"]);
    }
    run(cargo.arg("--").arg(params.to_string()).arg(output))?;
    Ok(())
}

pub(super) fn changed_previews(baseline: &Baseline) -> Result<HashSet<String>> {
    let dir = baseline.source.path();
    let catalog = |root: &Path, before: bool| -> Result<HashMap<String, u64>> {
        let path = dir.join(if before { "before.json" } else { "after.json" });
        render_snapshot(root, &path, before, &json!({"catalog": true}))?;
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    };
    let before = catalog(dir, true).context("Cannot render committed previews")?;
    let after = catalog(workspace(), false).context("Cannot render working tree previews")?;
    Ok(after
        .into_iter()
        .filter_map(|(name, hash)| (before.get(&name) != Some(&hash)).then_some(name))
        .collect())
}

// A single export lives as long as the gallery or any renderer using it.
// Keep compressed stages in its temporary directory, not every full window in RAM.
pub(super) struct Baseline {
    pub head: String,
    modified: u64,
    source: TempDir,
    requests: Vec<Settings>,
}

impl Baseline {
    pub fn preload(&self, settings: Settings) -> Option<super::Selection> {
        let frames = self.frames(&settings, self.modified, false, None);
        if !frames.complete() {
            return None;
        }
        Some(super::Selection {
            images: frames.finish(&settings, self).ok()?,
            settings,
            head: self.head.clone(),
            modified: self.modified,
        })
    }

    pub fn frames(
        &self,
        settings: &Settings,
        modified: u64,
        refresh: bool,
        previous: Option<(u64, Comparison)>,
    ) -> Frames {
        if let Some((revision, images)) = previous {
            return Frames {
                before: Some(images.before),
                after: (!refresh && revision == modified).then_some(images.after),
            };
        }
        let Some(index) = self.requests.iter().position(|request| request == settings) else {
            return Frames::default();
        };
        Frames {
            before: self.read(index, true),
            after: if !refresh && self.modified == modified {
                self.read(index, false).flatten()
            } else {
                None
            },
        }
    }

    pub fn warm(&self, before: bool) -> Result<()> {
        let dir = self.source.path();
        let frames = dir.join(if before { "before" } else { "after" });
        fs::create_dir(&frames)?;
        let requests = frames.join("requests.json");
        let params = self
            .requests
            .iter()
            .map(|settings| &settings.params)
            .collect::<Vec<_>>();
        fs::write(&requests, serde_json::to_vec(&params)?)?;
        let root = if before { dir } else { workspace() };
        render_snapshot(root, &frames, before, &json!({"batch": requests}))
    }

    fn bytes(&self, index: usize, before: bool) -> std::io::Result<Vec<u8>> {
        fs::read(
            self.source
                .path()
                .join(if before { "before" } else { "after" })
                .join(format!("{index}.qoi")),
        )
    }

    // The full-size frames also catch differences specific to the current viewport.
    pub fn native_changes(&self) -> Result<HashSet<String>> {
        let mut names = HashSet::new();
        for (index, settings) in self.requests.iter().enumerate() {
            if self.bytes(index, true)? != self.bytes(index, false)? {
                names.insert(settings.params["story"].as_str().unwrap().to_owned());
            }
        }
        Ok(names)
    }

    // An empty file marks a story or case that did not exist at HEAD.
    // Missing or unreadable cache files fall back to a normal one-shot render.
    fn read(&self, index: usize, before: bool) -> Option<Option<Arc<RenderImage>>> {
        let bytes = self.bytes(index, before).ok()?;
        if bytes.is_empty() {
            return Some(None);
        }
        let frame = image::load_from_memory_with_format(&bytes, image::ImageFormat::Qoi)
            .ok()?
            .into_rgba8();
        let settings = &self.requests[index];
        let size = settings.size.to_device_pixels(settings.scale);
        if frame.dimensions() != (size.width.0 as u32, size.height.0 as u32) {
            return None;
        }
        Some(Some(to_render_image(frame)))
    }

    pub fn open(head: String, modified: u64, requests: Vec<Settings>) -> Result<Self> {
        ensure!(head.len() >= 7, "Cannot find the current Git commit.");
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let archive = root.join("source.tar");
        run(Command::new("git")
            .current_dir(workspace())
            .args(["archive", "--format=tar", "--output"])
            .arg(&archive)
            .arg(&head)
            .arg("."))?;
        run(Command::new("tar")
            .current_dir(root)
            .args(["-xmf"])
            .arg(&archive))?;
        // HEAD can predate the review tools. Supply only the rendering harness.
        let crate_dir = root.join("crates/storyboard");
        fs::create_dir_all(crate_dir.join("examples"))?;
        fs::write(
            crate_dir.join("examples/before.rs"),
            include_bytes!("../../examples/snapshot.rs"),
        )?;
        let stage = crate_dir.join("src/stage.rs");
        if !stage.exists() {
            fs::write(stage, include_bytes!("../stage.rs"))?;
        }
        Ok(Self {
            head,
            source: temp,
            modified,
            requests,
        })
    }
}

#[derive(Clone)]
pub(super) struct Comparison {
    pub commit: String,
    pub before: Option<Arc<RenderImage>>,
    pub identical: bool,
    pub after: Arc<RenderImage>,
}

pub(super) fn run(command: &mut Command) -> Result<String> {
    let output = command
        .output()
        .with_context(|| format!("Cannot start {}", command.get_program().to_string_lossy()))?;
    let error = String::from_utf8_lossy(&output.stderr);
    ensure!(output.status.success(), "{}", error.trim());
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn crop(frame: &RgbaImage, area: Bounds<Pixels>, scale: f32) -> RgbaImage {
    let rect = area.to_device_pixels(scale).map(|p| p.0.max(0) as u32);
    image::imageops::crop_imm(
        frame,
        rect.left(),
        rect.top(),
        rect.size.width,
        rect.size.height,
    )
    .to_image()
}

fn to_render_image(mut frame: RgbaImage) -> Arc<RenderImage> {
    // GPUI's atlas takes BGRA, while its screenshot API returns RGBA.
    for pixel in frame.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([Frame::new(frame)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, MouseButton, TestAppContext, point, px, size};

    #[test]
    fn preview_uses_display_scale_and_converts_to_bgra() {
        let mut frame = RgbaImage::new(32, 24);
        frame.put_pixel(4, 6, image::Rgba([6, 12, 24, 255]));
        let area = Bounds::new(point(px(2.), px(3.)), size(px(5.), px(4.)));
        let selected = crop(&frame, area, 2.);
        assert_eq!(selected.dimensions(), (10, 8));
        assert_eq!(
            to_render_image(selected).as_bytes(0).unwrap()[..4],
            [24, 12, 6, 255]
        );
    }

    #[test]
    fn cached_pairs_require_matching_settings_and_revision() {
        let settings = Settings {
            size: size(px(2.), px(3.)),
            scale: 2.,
            viewport: size(px(8.), px(6.)),
            params: json!({"story": "Button", "dark": false}),
        };
        let baseline = Baseline {
            head: "1234567890".into(),
            source: tempfile::tempdir().unwrap(),
            modified: 13,
            requests: vec![settings.clone()],
        };
        let path = baseline.source.path();
        for (dir, red) in [("before", 4), ("after", 12)] {
            fs::create_dir(path.join(dir)).unwrap();
            RgbaImage::from_pixel(4, 6, image::Rgba([red, 3, 5, 255]))
                .save(path.join(dir).join("0.qoi"))
                .unwrap();
        }
        let cached = baseline.preload(settings.clone()).unwrap();
        assert_eq!(cached.images.commit, "1234567");
        assert!(!cached.images.identical);
        assert_eq!(
            &cached.images.after.as_bytes(0).unwrap()[..4],
            &[5, 3, 12, 255]
        );
        for (modified, refresh) in [(14, false), (13, true)] {
            let partial = baseline.frames(&settings, modified, refresh, None);
            assert!(partial.before.unwrap().is_some());
            assert!(partial.after.is_none());
        }
        let mut other = settings.clone();
        other.params["dark"] = json!(true);
        assert!(baseline.preload(other).is_none());
        let mut other = settings.clone();
        other.viewport.width = px(10.);
        assert!(baseline.preload(other).is_none());
        fs::write(path.join("before/0.qoi"), []).unwrap();
        assert!(
            baseline
                .preload(settings.clone())
                .unwrap()
                .images
                .before
                .is_none()
        );
        fs::write(path.join("after/0.qoi"), b"unfinished").unwrap();
        assert!(baseline.preload(settings).is_none());
    }

    #[gpui::test]
    #[ignore = "renders both catalogs and needs a GPU"]
    fn startup_prepares_every_case_for_compare(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(Gallery::new);
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.simulate_scale_factor_change(2.);
        cx.run_until_parked();
        cx.update(|window, cx| gallery.update(cx, |g, cx| g.scan_changes(window, cx)));
        cx.run_until_parked();
        let initial = gallery.read_with(cx, |g, _| {
            assert!(!g.changes.scanning);
            assert_eq!(g.changes.error, None);
            let source = g.changes.baseline.as_ref().unwrap();
            assert_eq!(
                source.requests.len(),
                crate::stories::STORIES
                    .iter()
                    .map(|story| story.cases.len().max(1))
                    .sum::<usize>()
            );
            for i in 0..source.requests.len() {
                assert!(source.bytes(i, true).is_ok());
                assert!(!source.bytes(i, false).unwrap().is_empty());
            }
            g.changes.selected.as_ref().unwrap().images.clone()
        });
        let compare = cx.debug_bounds("Compare").unwrap();
        let start = std::time::Instant::now();
        cx.simulate_click(compare.center(), Modifiers::none());
        cx.run_until_parked();
        eprintln!("First comparison after startup: {:?}", start.elapsed());
        gallery.read_with(cx, |g, _| {
            let images = g
                .review
                .as_ref()
                .unwrap()
                .images
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap();
            assert_eq!(images.after.id, initial.after.id);
            assert_eq!(
                images.before.as_ref().unwrap().id,
                initial.before.unwrap().id
            );
        });
    }

    #[gpui::test]
    #[ignore = "builds the current Git commit and needs a GPU"]
    fn render_both_revisions(cx: &mut TestAppContext) {
        let (gallery, cx) = crate::tests::focus_story(cx, "Workspace");
        cx.simulate_resize(size(px(1160.), px(780.)));
        gallery.update(cx, |g, _| g.story.set("document", 2));
        let settings = cx.update(|window, cx| Settings::new(gallery.read(cx), window));
        let compare = cx.debug_bounds("Compare").unwrap();
        cx.simulate_click(compare.center(), Modifiers::none());
        cx.run_until_parked();
        let comparison = gallery.read_with(cx, |g, _| {
            g.review
                .as_ref()
                .unwrap()
                .images
                .clone()
                .expect("comparison completed")
                .unwrap()
        });
        let size = settings.size.to_device_pixels(settings.scale);
        let before = comparison.before.unwrap();
        assert_eq!(before.size(0), size);
        assert_eq!(comparison.after.size(0), size);
        assert_ne!(before.id, comparison.after.id);
        for image in [before, comparison.after.clone()] {
            let bytes = image.as_bytes(0).unwrap();
            assert!(bytes.as_chunks::<4>().0.iter().any(|p| p != &bytes[..4]));
        }

        let stage = cx.debug_bounds("story-stage").unwrap();
        let end = point(stage.left() + stage.size.width * 0.25, stage.center().y);
        cx.simulate_mouse_down(stage.center(), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        gallery.read_with(cx, |g, _| {
            let review = g.review.as_ref().unwrap();
            assert!(!review.dragging);
            assert!((review.split - 0.25).abs() < 0.01);
        });
        for (index, id) in [(0, "tab-0"), (2, "tab-2"), (1, "tab-1")] {
            let tab = cx.debug_bounds(id).unwrap();
            cx.simulate_click(tab.center(), Modifiers::none());
            gallery.read_with(cx, |g, _| {
                assert_eq!(g.review.as_ref().unwrap().view, index)
            });
        }

        cx.simulate_keystrokes("ctrl-k b u t t o n enter");
        gallery.read_with(cx, |g, _| {
            assert!(g.review.as_ref().unwrap().images.is_none())
        });
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        gallery.read_with(cx, |g, _| {
            assert_eq!(g.story.definition.name, "Button");
            let images = g
                .review
                .as_ref()
                .unwrap()
                .images
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap();
            assert_ne!(images.after.id, comparison.after.id);
            assert!(images.before.is_some());
        });
        cx.simulate_keystrokes("escape");
        gallery.read_with(cx, |g, _| assert!(g.review.is_none()));
    }
}
