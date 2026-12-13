use crate::{Gallery, catalog::Control};
use anyhow::{Context, Result, ensure};
use gpui::{Bounds, Pixels, RenderImage, Size, Window};
use image::{Frame, RgbaImage};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, sync::Arc};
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

fn workspace() -> &'static Path {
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
        let size = gallery.stage_bounds.get().size;
        let viewport = window.viewport_size();
        let scale = window.scale_factor();
        let story = &gallery.story;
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

    fn render(&self, root: &Path, output: &Path, before: bool) -> Result<Option<Arc<RenderImage>>> {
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
        run(cargo.arg("--").arg(self.params.to_string()).arg(output))?;
        let pixels = fs::read(output)?;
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

    pub fn compare(&self, baseline: &mut Baseline) -> Result<Comparison> {
        let root = baseline.source.path();
        let commit = baseline.head[..7].to_owned();
        // A working-tree edit cannot change the matching committed frame.
        let before = match &baseline.frame {
            Some((settings, frame)) if settings == self => frame.clone(),
            _ => {
                let frame = self
                    .render(root, &root.join("before.rgba"), true)
                    .with_context(|| format!("Cannot render Before at {commit}"))?;
                baseline.frame = Some((self.clone(), frame.clone()));
                frame
            }
        };
        let after = self
            .render(workspace(), &root.join("after.rgba"), false)
            .context("Cannot render After from the working tree")?
            .context("This story or case no longer exists in the working tree.")?;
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

// Reuse the exported sources while browsing components at the same commit.
pub(super) struct Baseline {
    head: String,
    source: TempDir,
    frame: Option<(Settings, Option<Arc<RenderImage>>)>,
}

impl Baseline {
    pub fn get(current: &mut Option<Self>, head: String) -> Result<&mut Self> {
        if current.as_ref().is_none_or(|source| source.head != head) {
            *current = Some(Self::open(head)?);
        }
        Ok(current.as_mut().unwrap())
    }

    fn open(head: String) -> Result<Self> {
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
            frame: None,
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

fn run(command: &mut Command) -> Result<String> {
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
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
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
