use super::snapshot::run;
use crate::{catalog::Section, stories::STORIES};
use anyhow::Result;
use std::{collections::HashSet, path::Path, process::Command};

const COMPONENTS: &str = "crates/components/";
const CONTROLS: &str = "crates/components/src/controls/";
const PREVIEWS: &str = "crates/storyboard/fixtures/src/previews/";
const VIEWS: &str = "crates/app/src/views/";
const SCREENS: &str = "crates/app/src/screens/";
const REGISTRATIONS: &str = "crates/storyboard/src/stories/";

pub(super) fn changed(root: &Path, head: &str) -> Result<HashSet<String>> {
    let paths = |args: &[&str]| {
        run(Command::new("git").current_dir(root).args(args).args([
            "--",
            COMPONENTS,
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
    let assets = |directory: &str| files.split('\0').any(|p| p.starts_with(directory));
    let components = modules(&files, "crates/components/src/");
    let icons = components.contains("icon") || assets("crates/components/assets/icons/");
    let fonts = assets("crates/components/assets/fonts/");
    let controls = modules(&files, CONTROLS);
    let previews = modules(&files, PREVIEWS);
    let mut views = modules(&files, VIEWS);
    let screens = modules(&files, SCREENS);
    let registrations = modules(&files, REGISTRATIONS);
    // Review presentation spans the changes list and the entity document.
    if views.contains("propagation")
        || files.split('\0').any(|path| {
            path.strip_prefix(VIEWS).is_some_and(|p| {
                p.starts_with("entity_view/refresh") || p.starts_with("entity_view/comments")
            })
        })
    {
        views.insert("review");
    }
    Ok(STORIES
        .iter()
        .filter(|story| {
            let Some(module) = Path::new(story.source_file)
                .file_stem()
                .and_then(|s| s.to_str())
            else {
                return false;
            };
            registrations.contains(module)
                || previews.contains(module)
                || (story.composable && previews.contains("placeholder"))
                || match story.section {
                    Section::Foundations => match story.name {
                        "Icons" => icons,
                        "Colors" => components.contains("theme"),
                        "Typography" => components.contains("theme") || fonts,
                        _ => false,
                    },
                    Section::Components => {
                        let name = story.name.to_lowercase().replace(' ', "_");
                        controls.contains(name.as_str())
                    }
                    // A standalone view can be implemented alongside its screen.
                    Section::Views | Section::Screens => {
                        views.contains(module)
                            || screens.contains(module)
                            || (views.contains("child_actions")
                                && matches!(story.name, "Children" | "Child dialog"))
                    }
                }
        })
        .map(|story| story.name.to_owned())
        .collect())
}

// Both input.rs and input/editor.rs belong to the input module.
fn modules<'a>(files: &'a str, directory: &str) -> HashSet<&'a str> {
    files
        .split('\0')
        .filter(|path| !path.ends_with("/tests.rs") && !path.contains("/tests/"))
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
        write(COMPONENTS, "src/theme.rs", "text metrics and colors")?;
        write(COMPONENTS, "assets/icons/check.svg", "icon")?;
        write(VIEWS, "child_actions/dialogs.rs", "dialog")?;
        write(REGISTRATIONS, "right_sidebar/tests.rs", "test only")?;
        write(PREVIEWS, "tabs.rs", "preview")?;
        write(REGISTRATIONS, "mod.rs", "registry")?;
        write(CONTROLS, "input/editor.rs", "new")?;
        fs::write(root.join(".gitignore"), "slider.rs")?;
        write(CONTROLS, "slider.rs", "ignored")?;
        let names = changed(&root, &head)?;
        for name in [
            "Button",
            "Tabs",
            "Window layout",
            "Activity bar",
            "Tab bar",
            "Agent chat",
            "Workspace",
            "Changes sidebar",
            "Commit",
            "Branches",
            "Entity",
            "Changes",
            "Review",
            "Checkbox",
            "Switch",
            "Colors",
            "Typography",
            "Icons",
            "Children",
            "Child dialog",
            "Input",
        ] {
            assert!(names.contains(name), "Missing {name} in {names:?}");
        }
        for name in [
            "Slider",
            "Inspector",
            "Workspace setup",
            "Entity view",
            "Search",
        ] {
            assert!(!names.contains(name), "Unexpected {name} in {names:?}");
        }
        write(PREVIEWS, "placeholder.rs", "slot style")?;
        let names = changed(&root, &head)?;
        for story in STORIES.iter().filter(|s| s.composable) {
            assert!(names.contains(story.name), "{}", story.name);
        }
        assert!(!names.contains("Search"));
        write(
            SCREENS,
            "workspace_setup/marketplace.rs",
            "shared setup view",
        )?;
        write(PREVIEWS, "right_sidebar.rs", "preview only")?;
        write(VIEWS, "entity_view/refresh/diff/source.rs", "nested review")?;
        let names = changed(&root, &head)?;
        for name in [
            "Workspace setup",
            "Root type picker",
            "Inspector",
            "Source diff",
        ] {
            assert!(names.contains(name), "Missing {name} in {names:?}");
        }
        Ok(())
    }
}
