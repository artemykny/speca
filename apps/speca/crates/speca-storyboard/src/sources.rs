use crate::stories::STORIES;
use std::{collections::HashSet, path::Path};
use storyboard::{Project, Section};

pub const PROJECT: Project<'static> = Project {
    workspace: concat!(env!("CARGO_MANIFEST_DIR"), "/../.."),
    package: env!("CARGO_PKG_NAME"),
    binary: env!("CARGO_BIN_NAME"),
    commit: baseline::COMMIT,
    watch: &[
        "Cargo.toml",
        "Cargo.lock",
        "crates/app/Cargo.toml",
        "crates/app/src",
        "crates/components",
        "crates/storyboard",
        "crates/speca-storyboard",
    ],
    changes: changed,
};

#[cfg(test)]
const COMPONENTS: &str = "crates/components/";
const CONTROLS: &str = "crates/components/src/controls/";
const PREVIEWS: &str = "crates/speca-storyboard/src/previews/";
const VIEWS: &str = "crates/app/src/views/";
const SCREENS: &str = "crates/app/src/screens/";
const REGISTRATIONS: &str = "crates/speca-storyboard/src/stories/";

fn changed(files: &[&str]) -> HashSet<String> {
    let assets = |directory: &str| files.iter().any(|p| p.starts_with(directory));
    let components = modules(files, "crates/components/src/");
    let icons = components.contains("icon") || assets("crates/components/assets/icons/");
    let fonts = assets("crates/components/assets/fonts/");
    let controls = modules(files, CONTROLS);
    let previews = modules(files, PREVIEWS);
    let mut views = modules(files, VIEWS);
    let screens = modules(files, SCREENS);
    let registrations = modules(files, REGISTRATIONS);
    // Review presentation spans the changes list and the entity document.
    if views.contains("propagation")
        || files.iter().any(|path| {
            path.strip_prefix(VIEWS).is_some_and(|p| {
                p.starts_with("entity_view/refresh") || p.starts_with("entity_view/comments")
            })
        })
    {
        views.insert("review");
    }
    STORIES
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
                    Section::Views | Section::Screens | Section::Scenarios => {
                        views.contains(module)
                            || screens.contains(module)
                            || (views.contains("child_actions")
                                && matches!(story.name, "Children" | "Child dialog"))
                    }
                }
        })
        .map(|story| story.name.to_owned())
        .collect()
}

// Both input.rs and input/editor.rs belong to the input module.
fn modules<'a>(files: &[&'a str], directory: &str) -> HashSet<&'a str> {
    files
        .iter()
        .copied()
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
    use anyhow::Result;
    use std::{fs, process::Command};

    fn run(cmd: &mut Command) -> Result<String> {
        let output = cmd.output()?;
        anyhow::ensure!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(String::from_utf8(output.stdout)?.trim().to_owned())
    }

    #[test]
    fn identifies_staged_unstaged_and_new_modules_in_a_nested_workspace() -> Result<()> {
        let repo = tempfile::tempdir()?;
        let root = repo.path().join("apps/speca");
        let project = Project {
            workspace: root.to_str().unwrap(),
            ..PROJECT
        };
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
        assert!(project.changed_sources(&head)?.is_empty());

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
        let names = project.changed_sources(&head)?;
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
        let names = project.changed_sources(&head)?;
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
        let names = project.changed_sources(&head)?;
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
