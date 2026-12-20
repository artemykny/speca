use super::snapshot::run;
use crate::{catalog::Section, stories::STORIES};
use anyhow::Result;
use std::{collections::HashSet, path::Path, process::Command};

const CONTROLS: &str = "crates/components/src/controls/";
const PREVIEWS: &str = "crates/storyboard/fixtures/src/previews/";
const VIEWS: &str = "crates/app/src/views/";
const SCREENS: &str = "crates/app/src/screens/";
const REGISTRATIONS: &str = "crates/storyboard/src/stories/";

pub(super) fn changed(root: &Path, head: &str) -> Result<HashSet<String>> {
    let paths = |args: &[&str]| {
        run(Command::new("git").current_dir(root).args(args).args([
            "--",
            CONTROLS,
            PREVIEWS,
            VIEWS,
            SCREENS,
            REGISTRATIONS,
        ]))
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
    let controls = modules(&files, CONTROLS);
    let previews = modules(&files, PREVIEWS);
    let views = modules(&files, VIEWS);
    let screens = modules(&files, SCREENS);
    let registrations = modules(&files, REGISTRATIONS);
    Ok(STORIES
        .iter()
        .filter(|story| {
            let name = story.name.to_lowercase().replace(' ', "_");
            let file = Path::new(story.source_file)
                .file_stem()
                .and_then(|s| s.to_str());
            // Inline page declarations in the registry render from separate modules.
            let preview = match file {
                Some("mod") if story.group == "Foundations" => "foundations",
                Some("mod") | None => &name,
                Some(module) => module,
            };
            // App registrations share their module name with the implementation.
            registrations.contains(preview)
                || match story.section {
                    Section::Components => {
                        previews.contains(preview)
                            || (!story.full && controls.contains(name.as_str()))
                    }
                    Section::Views => views.contains(preview),
                    Section::Screens => screens.contains(preview),
                }
        })
        .map(|story| story.name.to_owned())
        .collect())
}

// Both input.rs and input/editor.rs belong to the input module.
fn modules<'a>(files: &'a str, directory: &str) -> HashSet<&'a str> {
    files
        .split('\0')
        .filter_map(|path| {
            path.strip_prefix(directory)?
                .strip_suffix(".rs")?
                .split('/')
                .next()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn identifies_staged_unstaged_and_new_modules_in_a_nested_workspace() -> Result<()> {
        let repo = tempfile::tempdir()?;
        let root = repo.path().join("apps/speca");
        let git = |args: &[&str]| run(Command::new("git").current_dir(&root).args(args));
        let write = |dir: &str, file: &str, text: &str| {
            let path = root.join(dir).join(file);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, text)
        };
        write(CONTROLS, "button.rs", "before")?;
        write(REGISTRATIONS, "window_layout.rs", "before")?;
        run(Command::new("git")
            .current_dir(repo.path())
            .args(["init", "-q"]))?;
        git(&["add", "."])?;
        let head = git(&["write-tree"])?;
        assert!(changed(&root, &head)?.is_empty());

        write(CONTROLS, "button.rs", "staged")?;
        git(&["add", "."])?;
        write(REGISTRATIONS, "window_layout.rs", "unstaged")?;
        write(VIEWS, "agentic_chat/workspace.rs", "new")?;
        write(VIEWS, "left_sidebar.rs", "shared")?;
        write(SCREENS, "workspace.rs", "new")?;
        write(REGISTRATIONS, "selection.rs", "shared")?;
        write(PREVIEWS, "foundations.rs", "shared")?;
        write(PREVIEWS, "tabs.rs", "preview")?;
        write(REGISTRATIONS, "mod.rs", "registry")?;
        write(CONTROLS, "input/editor.rs", "new")?;
        fs::write(root.join(".gitignore"), "slider.rs")?;
        write(CONTROLS, "slider.rs", "ignored")?;
        assert_eq!(
            changed(&root, &head)?,
            [
                "Button",
                "Tabs",
                "Window layout",
                "Agentic chat",
                "Workspace",
                "Plan",
                "Changes",
                "Commit",
                "Branches",
                "Workspace screen",
                "Checkbox",
                "Switch",
                "Colors",
                "Typography",
                "Input"
            ]
            .map(str::to_owned)
            .into()
        );
        Ok(())
    }
}
