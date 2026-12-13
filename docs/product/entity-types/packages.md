# Entity type packages

An `Entity type package` is an entity containing one or more [type definitions](definition.md). Users create local packages in the workspace repository. Each type is available in that workspace as soon as the user defines it.

The UI and JavaScript SDK use the same format for types and packages. Their packages appear together in the workspace’s entity type package list.

## Sharing

Authors can keep packages in the workspace repository or a dedicated Git repository. Pushing a commit shares its packages with everyone who can read the remote repository. Before sharing, check the [dependency rules for remote installation](#package-dependencies).

## Installation

Installing a package makes all its entity types available in the workspace. Users can specify the package in either of two ways.

- Select it from an **entity type marketplace**, a Git repository that hosts packages.
- Provide the Git repository URL and the path to the package within it.

Speca installs the package from the commit at the remote repository’s `HEAD`. Reinstalling the package applies updates.

If any change is blocked, Speca rejects the entire update, including changes to package dependencies, and reports the cause. For a blocked [type removal](definition.md#removing-a-type), Speca identifies the remaining references.

## Package dependencies

A package depends on another package when one of its types uses a type from that package. Speca automatically installs dependencies with the package.

- A local package can depend on other local packages and on packages installed from Git repositories.
- Speca can install a remote package only if all its direct and indirect dependencies are in the same repository as the package.
