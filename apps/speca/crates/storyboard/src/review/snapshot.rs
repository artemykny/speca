use crate::{Catalog, Gallery};
use anyhow::{Context, Result, ensure};
use gpui::Window;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
    process::Command,
};

/// Cargo target and Git paths used by Changed, Compare and Rebuild.
/// The target's `snapshot` feature must enable `storyboard/snapshot`.
#[derive(Clone, Copy)]
pub struct Project<'a> {
    pub workspace: &'a str,
    pub package: &'static str,
    pub binary: &'static str,
    pub commit: Option<&'static str>,
    pub watch: &'static [&'static str],
    /// Map workspace-relative paths to story names.
    pub changes: fn(&[&str]) -> HashSet<String>,
}

impl Project<'_> {
    pub fn changed_sources(self, head: &str) -> Result<HashSet<String>> {
        let paths = |args: &[&str]| {
            run(Command::new("git")
                .current_dir(self.workspace)
                .args(args)
                .arg("--")
                .args(self.watch))
        };
        let mut files = paths(&[
            "diff",
            "--relative",
            "--name-only",
            "--no-renames",
            "-z",
            head,
        ])?;
        files.push_str(&paths(&[
            "ls-files",
            "--others",
            "--exclude-standard",
            "-z",
        ])?);
        Ok((self.changes)(
            &files.split_terminator('\0').collect::<Vec<_>>(),
        ))
    }

    // Only watch files that can affect the rendered stories. In particular,
    // generated images and Cargo output must not trigger another comparison.
    pub(super) fn revision(self) -> (String, u64) {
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
        for path in self.watch {
            let path = Path::new(self.workspace).join(path);
            if path.is_dir() {
                visit(&path, &mut hash);
            } else {
                fs::metadata(path)
                    .and_then(|m| m.modified())
                    .ok()
                    .hash(&mut hash);
            }
        }
        let head = run(Command::new("git")
            .current_dir(self.workspace)
            .args(["rev-parse", "HEAD"]))
        .unwrap_or_default();
        (head, hash.finish())
    }

    pub(super) fn cargo(self, command: &str) -> Command {
        let binary = Path::new(env!("CARGO"));
        let mut cargo = Command::new(binary);
        // A macOS app opened from Finder may not inherit the shell's Rust PATH.
        let rustc = binary.with_file_name(format!("rustc{}", std::env::consts::EXE_SUFFIX));
        if rustc.is_file() {
            cargo.env("RUSTC", rustc);
        }
        cargo.current_dir(self.workspace).args([
            command,
            "--quiet",
            "--offline",
            "--locked",
            "-p",
            self.package,
            "--bin",
            self.binary,
        ]);
        cargo
    }

    pub(super) fn changed_previews(self, requests: Value) -> Result<HashSet<String>> {
        let names = run(self
            .cargo("run")
            .args(["--features", "snapshot", "--", "--snapshot"])
            .arg(requests.to_string()))?;
        Ok(serde_json::from_str(&names)?)
    }
}

pub(super) fn requests<C: Catalog>(gallery: &Gallery<C>, window: &Window) -> Value {
    let viewport = window.viewport_size();
    let mut stages = HashMap::<_, Vec<_>>::new();
    for (story, size) in gallery.stage_sizes(window) {
        stages
            .entry(story)
            .or_default()
            .push([f32::from(size.width), f32::from(size.height)]);
    }
    json!({
        "viewport": [f32::from(viewport.width), f32::from(viewport.height)],
        "scale": window.scale_factor(),
        "dark": gallery.theme.dark,
        "grid": gallery.grid,
        "stages": stages,
    })
}

pub(super) fn run(command: &mut Command) -> Result<String> {
    let output = command
        .output()
        .with_context(|| format!("Cannot start {}", command.get_program().to_string_lossy()))?;
    let error = String::from_utf8_lossy(&output.stderr);
    ensure!(output.status.success(), "{}", error.trim());
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{Demo, Gallery};
    use gpui::{TestAppContext, px, size};

    #[gpui::test]
    fn scan_includes_every_case_at_display_scale(cx: &mut TestAppContext) {
        let (gallery, cx) = cx.add_window_view(Gallery::new);
        cx.simulate_resize(size(px(1160.), px(780.)));
        cx.simulate_scale_factor_change(2.);
        cx.run_until_parked();
        let params = cx.update(|window, cx| requests(gallery.read(cx), window));
        assert_eq!(params["viewport"], json!([1160., 780.]));
        assert_eq!(params["scale"], 2.);
        for story in Demo::STORIES {
            assert_eq!(
                params["stages"][story.name].as_array().unwrap().len(),
                story.cases.len().max(1),
                "{}",
                story.name
            );
        }
    }
}
