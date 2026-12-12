# Product documentation plan

## Rules

- For “apply p.N from plan”, complete only the numbered task and its checks. Keep task numbers stable. If the task is already checked, verify the result and report any gaps.
- Read the [repository guidelines](../AGENTS.md), [documentation guidelines](AGENTS.md), and [product guidelines](product/AGENTS.md). Resolve paths from `docs/` and bare filenames in domain tasks from `product/<domain>/`.
- Before editing, read the current product pages, their incoming links, and the related specifications. Account for each rule, exception, and workflow, including those found only in examples. Ask about unclear behavior before changing it.
- For each domain, compare workflows with existing [specification scenarios](specification/README.md#specification-schema). Extend coverage only where it is missing. Remove the workflow from product once the scenarios cover its outcomes. Preserve the underlying rules.
- Update affected indexes, links, heading anchors, and specification sources in the same task. Check that each source still supports its scenario. Read the resulting pages and run `git diff --check`.
- Mark the requested task `[x]` here only after its checks pass. Report what changed and what you verified. If blocked, leave it unchecked and record the remaining work beside it.

## Domain migrations

- [x] **p.4 Entities** — Keep identity, content, and children in `structure.md`. Separate `brief.md`, `versions.md`, `dependencies.md`, `freshness.md`, `validity.md`, and `deletion.md`. Keep the agent API in `operations.md` and brief permissions in one place. Move autonomy rules, including the root default from `product/entity-types/bootstrap.md`, to `agent-autonomy.md`.
- [x] **p.5 Entity types** — Organize `definition.md`, `default-types.md`, `fields.md`, and `packages.md` from the existing definition, bootstrap, creation, and installation pages. Preserve the field-removal rule before dropping the walkthrough. Move workspace settings to `product/workspace/configuration.md` and setup steps to the workspace setup specification. Convert `product/examples.md` into a feature-directory migration scenario under `specification/entity-types/`.
- [ ] **p.6 Agents** — Keep the engine in `engine.md` and each agent’s responsibility in `roles.md`. Check Explorer behavior against project questions and the other roles against the change specifications.
- [ ] **p.7 Workspace** — Keep workspace contents and settings in `configuration.md` and browsing capabilities in `navigation.md`. Cover setup, navigation, direct edits, and session restoration in `specification/workspace/`. Move interface labels to design.
- [ ] **p.8 Version control** — Separate `repositories.md`, `branches.md`, `worktrees.md`, `branch-context.md`, and `git-operations.md`. Check repository opening, activation, switching, merging, closure, and deletion scenarios for preservation of edits, reviews, and recovery after failure.
- [ ] **p.9 Changes** — Retain `plan.md` for scope and proposal contents, `refresh.md` for context and results, and `propagation.md` for eligibility and ordering. Cover execution, review, approval, conflicts, retries, and history in `specification/changes/`. Preserve the different lifetimes of plan and refresh comments.

## Final review

- [ ] **p.10** After p.4–p.9, validate all relative Markdown links and heading anchors under `docs/`. Check the product index and filenames against their contents. Review across domains for duplicate rules, inconsistent terms, and workflows left in product. Compare the final rules and scenarios with the requirements at Git revision `995a043e6f96`, including failures and boundaries. Fix any gaps before marking this complete.
