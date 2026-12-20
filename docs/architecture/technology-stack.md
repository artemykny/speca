# Technology stack

| Role | Choice | Use in Speca |
| --- | --- | --- |
| Desktop language | Rust | The [toolchain file](../../apps/speca/rust-toolchain.toml) pins the compiler for all desktop crates. |
| Build and dependency management | Cargo | One [workspace](../../apps/speca/Cargo.toml) sets the Rust edition and shared dependencies for all desktop crates. |
| Native UI | GPUI | [Storyboard](../design/README.md#run-the-native-storyboard) uses the [fixtures crate](../../apps/speca/crates/storyboard/fixtures/) for sample data and previews. The app and [component library](../../apps/speca/crates/components/src/controls.rs) build without fixtures. |
| Version control | Locally installed `git` | Speca ships without Git and uses the local executable for [repository operations](../product/version-control/git-operations.md) and [worktree management](../product/version-control/worktrees.md). |
| Local storage | Embedded database | Speca keeps the database for [local data](../product/workspace/configuration.md#shared-and-local-data) outside the Git repository and all its worktrees. |
| Agent integration | [`codex app-server`](https://developers.openai.com/codex/app-server/) | Speca starts and [resumes agent sessions](../specification/workspace/session-restoration.md) through the app server. |
| Entity type plugins | [Rust SDK](plugins/) | Authors implement [entity views and operations](plugins/extension-points.md). |
