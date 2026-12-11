# Documentation changes

Use the product and specification pages at `fe150c6` as the starting point. Choose an item by ID, edit the linked pages and tick the box when the revised text meets the **Check**.

**Earlier** identifies edits made before the review. **Review** identifies the follow-up fixes. When both appear, apply them together. If you skip an item that creates a section, link to the existing page until that section is available.

Four items use the workspace mockup to fill gaps in the written rules. Review D02 for rejected edits, V13 for merge eligibility and G03–G04 for concurrent refreshes.

| Area | Items | Scenarios before | Scenarios after all changes |
| --- | --- | ---: | ---: |
| [Workspace and agents](#workspace-and-agents) | W01–W05 | 7 | 7 |
| [Entities](#entities) | E01–E07 | 10 | 10 |
| [Dependencies and freshness](#dependencies-and-freshness) | D01–D07 | 7 | 10 |
| [Entity types](#entity-types) | T01–T14 | 13 | 17 |
| [Version control](#version-control) | V01–V18 | 24 | 31 |
| [Change planning](#change-planning) | P01–P12 | 10 | 13 |
| [Entity refresh](#entity-refresh) | R01–R15 | 13 | 20 |
| [Change propagation](#change-propagation) | G01–G10 | 8 | 12 |
| [Documentation indexes](#documentation-indexes) | I01–I04 | — | — |
| **Total across 58 capabilities** | **92 items** | **92** | **120** |

## Workspace and agents

- [ ] **W01. Put first-time setup in workspace configuration**
  - **Review** — Move setup from [default types][bootstrap] to an Initial setup section in [workspace configuration][configuration]. Define a workspace as a Git repository. Link the default types and installed packages to their guides and locate both configurations in the root `.speca/` directory. Point [setup scenarios][spec-workspace-setup] to configuration, link the autonomy rule and retain the existing brief conflict rule.
  - **Check** — Only a directory without a repository needs Git initialization on `main`. Setup runs only without Speca configuration. If no root `brief.md` exists, Speca creates it, configures the default types and sets root autonomy to **Ask first**.

- [ ] **W02. Cover existing work and repeated setup**
  - **Review** — Expand [workspace setup][spec-workspace-setup] into a table for an empty directory, one containing only a draft `tax.md`, and a repository with an existing commit on `main`. Start each without configuration or a root brief. Add a second action that reopens the configured repository.
  - **Check** — The first two cases start on `main`. The draft and existing commit survive their respective cases. Reopening recognizes the generated brief without a conflict.

- [ ] **W03. Protect a pre-existing root brief**
  - **Review** — In [configuration][configuration] and [the conflict scenario][spec-workspace-setup], cover an unconfigured directory containing project notes in `brief.md`, both with and without Git.
  - **Check** — Setup stops, names the file and preserves the notes. Existing history survives. In a plain directory, Git has already initialized `main` when the conflict appears.

- [ ] **W04. Separate browsing from the three ways to change content**
  - **Earlier** — In [navigation](product/workspace/navigation.md), remove interface labels. Keep the ability to follow dependencies in either direction and compare recorded and current versions. Distinguish direct edits, planning and refresh comments, linking the last two to their workflows.
  - **Review** — Tie entity and type tabs to the current branch context (V02), so inspecting another branch does not switch tabs. Link freshness from entity inspection. Drop the generic changes index from [direct editing](specification/workspace/direct-editing.md).
  - **Check** — Changing `checkout.owner` from Payments to Orders directly starts no plan.

- [ ] **W05. Identify the agent and the result separately**
  - **Review** — In [agent roles](product/agents/roles.md), say the Explorer inspects the project to answer questions and the Refresher proposes and checks edits. Leave input details in the refresh guide. In [project questions](specification/workspace/project-questions.md), check the agent engine as part of the outcome.
  - **Check** — OpenAI Codex handles the request as the Explorer, and the answer calls for showing estimated tax before payment.

## Entities

- [ ] **E01. Keep an entity’s type fixed after creation**
  - **Earlier** — Put type immutability under Identity and metadata in [entity structure][structure]. Link to the migration example for changing types through a new entity. Cite the rule instead of the example in [child creation](specification/entities/child-creation.md).
  - **Review** — Remove the redundant list of entity parts from the introduction. Keep identity and default operations as the scenario sources. Have the parent create `mobile-login` as a Feature beside the existing `login` directory.
  - **Check** — The parent can list both children. Inspecting the new child reports Feature, even after the user tries to switch it to Directory.

- [ ] **E02. Trace an autonomy override through two generations**
  - **Review** — Separate metadata from the inheritance rule in [entity structure][structure]. Start [the autonomy scenario](specification/entities/agent-autonomy.md) with `features` set to **Ask first** and no descendant overrides. Switch it to **Act independently**, then override `login` back to **Ask first**.
  - **Check** — Both children and the grandchild inherit the first change. Only `login` and its child `login-spec` adopt the override. The other child, `checkout`, remains independent.

- [ ] **E03. Make a rename preserve identifiable revisions**
  - **Review** — In [child renaming](specification/entities/child-renaming.md), give `draft-spec` revisions `v1` and `v2` and an incoming test plan reference before the parent renames it to `login-spec`.
  - **Check** — The new name opens the same child, the test plan still resolves and both named revisions remain.

- [ ] **E04. Follow a move through dependencies and freshness**
  - **Review** — Cite graph constraints and freshness in [child moves](specification/entities/child-moving.md). Move a fresh `login` with two revisions from `features` to `archive`. Give `release-notes` a reference to the entity and `sign-in-tests` a reference to `login.limitations`.
  - **Check** — Both references resolve and history survives. The old parent no longer lists the child. Replacing the parent dependency with `archive` makes the moved entity outdated.

- [ ] **E05. Distinguish a parent’s operations from a child’s operations**
  - **Review** — In [entity operations][operations], group inspection and reading operations. Explain that types add operations, integrations implement them and agents edit child content through the child’s own operation. Combine the code tree, tests, npm build, formatting and schema generation into one example. Keep the AutoCAD mapping to a repository `.dwg` file.
  - **Check** — In [the operation scenario](specification/entities/entity-operations.md), the agent for `client` calls the edit operation on its child `login.js`. Reading the file through the API returns the message `Email required`.

- [ ] **E06. Specify who can edit and inspect a brief**
  - **Review** — In [the brief section][structure], describe a child’s brief as the parent’s expectations. Link to [default operations][operations] for agent permissions. State that users may edit any brief and the root agent may edit the root brief. Name the actors and expected text in [brief editing](specification/entities/brief-editing.md).
  - **Check** — Both agents read the intent set by `login` for `login-spec`. The parent’s agent can inspect the new field version. The user expands coverage from expired codes to expired and reused codes. In the root case, the agent reads the checkout goal and tax instruction. After the agent revises the latter, the user sees `Include local sales taxes`.

- [ ] **E07. Separate version IDs from commits and child changes**
  - **Earlier** — Use “version ID” consistently in [entity structure][structure] and [version tracking](specification/entities/version-tracking.md). Each committed revision has a version ID distinct from its Git hash.
  - **Review** — State that only edits to the entity’s own content advance its ID. Leave dependency examples in the scenario table. Compare known IDs after one edit at a time, reading the brief field through the parent.
  - **Check** — An uncommitted content edit advances the entity and that field. A brief edit advances only its field. Editing a child’s brief, adding a child, adding a dependency or updating its recorded version leaves the parent’s IDs unchanged.

## Dependencies and freshness

- [ ] **D01. Validate the whole dependency list**
  - **Review** — Link validity in [entity structure][structure] to the complete list in [graph constraints][dependencies]. Require the parent for children and the type definition for all entities except the definition of `Entity type` itself. Allow a whole target or one or more distinct content fields on it, never both. Follow the owning entity when checking a field for cycles.
  - **Check** — Point [the validation table](specification/entities/dependency-validation.md) to graph constraints and name field owners. Reject `login → features.summary` because the parent is already required, `login → login.owner` as self-reference, and `features → login` as a cycle. Keep the valid case of two distinct fields.

- [ ] **D02. Reject invalid direct edits without saving them**
  - **Review** — Put validation before saving in [graph constraints][dependencies]. Add attempts to remove a required target and to overlap a whole entity with one of its fields in [dependency editing][spec-dependency-editing].
  - **Check** — A new `login` retains both `features` at `v4` and the Feature definition at `v2` after either removal attempt. Adding `login.limitations` alongside `login` reports the overlap and preserves the original list.

- [ ] **D03. Distinguish field versions from whole-entity versions**
  - **Review** — Link [the dependency example][dependencies] to version IDs and distinguish the recorded version from the current one. Extend [dependency editing][spec-dependency-editing] so the parent adds a field reference, the child reads and removes it, the child adds a whole-entity reference, and the parent removes that.
  - **Check** — The field records `v3` even if it later reaches `v4`. Opening its owner lets the child read the field. Referencing the whole entity records its own `v5`. Each removal clears only its target.

- [ ] **D04. Separate permission to delete from reference cleanup**
  - **Review** — In [deletion rules][dependencies], reserve direct deletion for the parent and link the type removal restrictions. Plan approval confirms proposed deletions. For direct deletion, add a [confirmation table][spec-entity-deletion] by requester and parent autonomy. Keep the child on **Ask first**.
  - **Check** — User requests always prompt. An agent request skips confirmation and uses default cleanup only if the parent uses **Act independently**. Direct deletion can leave unresolved references. Link to the rule that they block refresh approval (R09).

- [ ] **D05. Test deletion across a subtree**
  - **Earlier** — Extend [deletion][dependencies] to descendants and their fields. In [the deletion scenario][spec-entity-deletion], nest `examples` under `login-spec` under `login`. Reference `login` from `release-notes` and `examples.body` from `sign-in-tests`.
  - **Review** — Start with valid owners and a confirmation pending. Cite entity validity and put the user’s response in a separate table.
  - **Check** — Declining preserves all three entities and both references. Confirming deletes the subtree. Default cleanup removes both references, while keeping them leaves both owners invalid.

- [ ] **D06. Define freshness before the first completed refresh**
  - **Earlier** — In [freshness][dependencies], compare inputs with the creation record until a refresh completes, then use the last completed refresh. Add [a new invoice scenario][spec-freshness] with no comments and `tax.rate` at `v2`.
  - **Check** — The new invoice starts fresh. A parent brief edit or a rate change to `v3` makes it outdated before any refresh.

- [ ] **D07. Compare identities and versions after refresh**
  - **Earlier** — In [the freshness table][spec-freshness], start with a fresh `sign-in-tests` using `intent` at `v2` and `login.limitations` at `v3`. Test adding or changing a brief field, removing a reference and leaving a comment.
  - **Review** — Add the whole `policy` entity at `v1`. Define [current inputs][dependencies] once as brief fields and dependency targets with their current version IDs. Link to recorded versions (R07) and open comments.
  - **Check** — The entity stays fresh with no changes or edits only to its own content or an unreferenced sibling field. Changing either input set or a version, replacing a field with another at the same version, or opening an entity or field comment makes it outdated.

## Entity types

- [ ] **T01. Apply default types to every workspace**
  - **Review** — In [default types][bootstrap], replace the sample tree with links to the root brief (W01) and type definitions. Drop the new-repository restriction from [default assignment](specification/entity-types/default-type-assignment.md).
  - **Check** — Include `Entity type package` and every `Entity type` subtype. Classify `docs/` as a `Directory` (a `File` subtype) and `docs/brief.md` as a `File`. Exclude the root brief and the entire `entity_types/` subtree from ordinary files and directories. Recognize `Feature` there as a type definition.

- [ ] **T02. Compare type definitions without repeating field rules**
  - **Earlier** — Point [field removal][spec-field-removal] at the field changes section before removing the field walkthrough it cites.
  - **Review** — In [type definitions][definition], link fields to entity structure. Explain named children, collections, presentation and how types extend the linked default operations for users and agents. Replace the repeated introduction and field walkthrough with a comparison table.
  - **Check** — Both examples have an `intent` brief. Give `Feature` a `limitations` field and a `specs` collection of `Spec` children. Give `Code directory` no content fields and a collection of `Directory` and `File` children. Link its file tree and test and build results to code integration.

- [ ] **T03. Show a local package using two sources**
  - **Review** — Link [package creation][creation] to definitions and specify that a type becomes available as soon as the user defines it. In [the local package case](specification/entity-types/package-creation.md), create `Product` with a `Feature` type allowing `Article` from local `Writing` and `Mockup` from Git-installed `Design`.
  - **Check** — Users can immediately create a `Feature` with either allowed child type.

- [ ] **T04. Test one field or child definition per row**
  - **Earlier** — In [type creation][creation], replace complexity labels with capabilities. Speca derives operations and presentation from fields chosen in the UI. Developers define both explicitly with the JavaScript SDK.
  - **Review** — Specify a shared type and package format, a single package list, allowed children, brief and content fields, and arrays or string-keyed maps of any supported type. Start [the definition table](specification/entity-types/type-definition.md) with `Region` and `Spec` available.
  - **Check** — Cover a formatted Markdown brief field `intent`, string `owner` set to `Identity`, only `draft` or `approved` for `status`, numeric `priority` set to `2`, boolean `public` set to `false`, a `Region` for `market`, a region list and counts keyed by region name. Allow a named `overview` child and additions to `specs`, both of type `Spec`.

- [ ] **T05. Distinguish unset fields from explicit empty values**
  - **Review** — Apply [field addition rules][definition] to brief and content fields. In [the addition scenarios](specification/entity-types/field-addition.md), add required brief field `audience` and identify optional `reviewer` as content.
  - **Check** — New fields start unset and invalidate existing entities. Setting `login.audience` to `Staff` restores validity. In the optional case, setting `login.reviewer` to `null` fixes only `login`. Explicitly marking `checkout.reviewer` empty fixes `checkout`.

- [ ] **T06. Rename a field that can receive references**
  - **Review** — In [the rename scenario](specification/entity-types/field-renaming.md), rename the `Feature` content field `owner` to `maintainer`. Point `sign-in-tests` at `login.owner` before the rename.
  - **Check** — Preserve `Identity` on `login` and `Payments` on `checkout`. Remove the old field from both entities and resolve the reference to `login.maintainer`.

- [ ] **T07. Compare both reference choices when removing a content field**
  - **Earlier** — Put type-wide removal under [field changes][definition] and link to deletion rules. In [field removal][spec-field-removal], cover keeping a broken reference outside a plan.
  - **Review** — Cite entity validity and combine both choices in one table. Verify that `login` and `checkout` retain `Feature.legacy` until confirmation and both lose it afterward.
  - **Check** — Default cleanup removes the `migration-plan` reference to `login.legacy`. Keeping it invalidates `migration-plan`. Its link to `login.owner` and the `release-notes` reference to all of `checkout` survive either choice.

- [ ] **T08. Limit confirmation to options still in use**
  - **Review** — In [selection removal](specification/entity-types/selection-option-removal.md), start with valid features `login` set to `draft` and `checkout` set to `approved`. Keep `draft` selectable until confirmation.
  - **Check** — Removing `draft` leaves its saved value visible with an error on invalid `login`. Keep `checkout` valid. When every feature is approved, remove `draft` without prompting.

- [ ] **T09. Check references before deleting a local type**
  - **Earlier** — Define uses in [type removal rules][definition] to include references from other definitions. Add a field-type case to [local removal](specification/entity-types/type-removal.md) even when no instance exists.
  - **Review** — Cite deletion rules. Test removing `Region` outside a plan with one use at a time. Cover the instance `europe`, field `Feature.market`, an allowed child of `Feature`, and a direct reference from `release-notes`.
  - **Check** — Each use blocks deletion and remains intact. With no uses, prompt for confirmation. Confirming removes only `Region` and leaves `Feature` available.

- [ ] **T10. Cover both package repositories**
  - **Review** — In [sharing instructions][creation], check remote dependency rules before committing and pushing. In [the sharing table](specification/entity-types/package-sharing.md), give a collaborator read access and push a commit containing `Product`.
  - **Check** — The collaborator can retrieve `Product` alongside workspace files or from a dedicated package repository.

- [ ] **T11. Test direct and indirect dependency locations**
  - **Review** — Separate [installation][installation] from dependencies and updates. Keep local packages free to use both local and Git-installed types. For remote packages, cover a marketplace or a Git URL plus package path, installation at remote `HEAD` and availability of every type. In [marketplace installation][spec-package-installation], start with nothing installed and let `Product` depend on `Writing`, which depends on `Text`.
  - **Check** — Install all three automatically if they share the marketplace repository. Reject `Product` if only `Writing`, only `Text`, or both are elsewhere.

- [ ] **T12. Reject the entire update if a removed type remains in use**
  - **Earlier** — Link [updates][installation] and [reinstallation tests][spec-package-installation] to type removal. Reinstall `Product` at a new `HEAD` adding `Milestone`. Remove one used type per case from the dependency chain in T11, with all three packages in one repository.
  - **Review** — Give updates their own section. Keep other types in each package to isolate the removal.
  - **Check** — Each error names the type and affected entity. Test `Product`’s `Feature` on `login`, `Writing`’s `Article` on `release-notes`, or `Text`’s `Paragraph` on `intro`. Preserve all installed versions, `.speca/` settings and entity types. Keep `Milestone` unavailable.

- [ ] **T13. Evaluate remaining uses after all proposed changes**
  - **Earlier** — In [update validation][installation], count only uses that would survive the update. In [the last-use case][spec-package-installation], reinstall `Product` after removing `Spec`. Its only use was in the allowed children of `Feature`.
  - **Check** — A retained entry blocks the update, names both types and leaves the package unchanged. Removing the entry too installs the new commit with `Spec` absent from both places.

- [ ] **T14. Verify a migrated feature before deleting its source**
  - **Earlier** — Once E01 defines type immutability, remove that rule from [directory migration](product/examples.md).
  - **Review** — Assume no outside references to `features/` or its contents. Link to type creation and deletion. Check that the parent accepts `Features` and the new collection accepts `Feature` children.
  - **Check** — Create a sibling `features_tmp` of type `Features` with a `login` child of type `Feature`. Populate its fields from `features/login/spec.md`. Verify the copy before confirming deletion. Rename the collection to `features` and commit the migration and definitions together.

## Version control

- [ ] **V01. Separate the default branch from the initial checkout**
  - **Review** — Group the existing default selection order and initial checkout under “Open a repository” in [Branches][branches]. Link [default selection](specification/version-control/default-branch-selection.md) and [repository opening](specification/version-control/repository-opening.md) to that section. Use consistent apostrophes in the saved-choice case.
  - **Check** — Opening on default `main` activates it in the project directory. Opening on `checkout` selects it but leaves it inactive and checked out there.

- [ ] **V02. Distinguish inspecting a branch from switching to it**
  - **Earlier** — Reuse an active branch’s worktree when it reopens.
  - **Review** — Define a worktree as an active branch’s editable directory in [Branches][branches]. Call the active branch in use “current” in [switching](specification/version-control/branch-switching.md) and [activation][spec-branch-activation]. Move the worktree reuse check from retry to the saved `Tax rules` tab example.
  - **Check** — Selecting inactive `checkout` shows history without creating a worktree or leaving `main`. Activation makes `checkout` current only after preparation. Reopening it retains the tab and the same single worktree.

- [ ] **V03. Reconcile saved branch activity with external changes**
  - **Review** — Qualify restart persistence in [Branches][branches] with a link to the external change rules. Trigger [external change scenarios](specification/version-control/external-changes.md) with terminal actions. Remove an active non-default worktree both during use and while Speca is closed.
  - **Check** — During use the Git branch stays available but becomes inactive. On startup a missing worktree prevents restoring active status.

- [ ] **V04. Require a first commit before creating another branch**
  - **Review** — Put the prerequisite for creation and activation in [Branches][branches]. In [branch creation](specification/version-control/branch-creation.md), try creating `checkout` before any commit on `main`, then test a collision with an inactive branch that has no worktree after the first commit.
  - **Check** — Neither attempt creates a branch or worktree. Retrying the conflict with the unused name `checkout-tax` creates both.

- [ ] **V05. Cover both activation choices on a clean checkout**
  - **Earlier** — In [Branches][branches] and [activation][spec-branch-activation], start on an inactive non-default branch in the project directory. Activating either branch puts default `main` in the project directory.
  - **Review** — Separate the clean case from a modified checkout (V06). Name the original inactive branch `checkout` and add a row for each choice.
  - **Check** — Requesting `main` leaves `checkout` inactive. Requesting `checkout` makes it current in its own worktree while `main` stays active.

- [ ] **V06. Preserve local changes when activating either branch**
  - **Earlier** — In [Branches][branches] and [activation][spec-branch-activation], start on `checkout` with different committed versions of `tax.md` across branches, one staged edit, a second unstaged edit and an untracked `notes.md` absent from `main`.
  - **Review** — Specify that the requested branch becomes current once both worktrees are ready.
  - **Check** — Either choice activates both branches. The project directory is clean on `main`. Only the separate `checkout` worktree has both edits with their original staging and the untracked file.

- [ ] **V07. Test preparation failure before retrying activation**
  - **Earlier** — In [Branches][branches] and [activation retries][spec-branch-activation], fail worktree setup while activating `checkout` with an uncommitted `tax.md` edit in the project directory.
  - **Review** — Check which branch becomes current after retry.
  - **Check** — Failure leaves the original checkout and edit intact, with `checkout` inactive. A successful retry makes it current with the edit in its separate worktree.

- [ ] **V08. Separate saved tabs from reviews and agent sessions**
  - **Earlier** — Start [branch closure][spec-branch-closing] on a clean current `checkout`.
  - **Review** — Group [branch context][branch-context] by action. Switching saves and restores tabs while agents and reviews stay on their branches. Closing saves tabs and clears reviews. Deletion forgets tabs. App exit stops agents but preserves tabs and resumable sessions. Link these rules from [Branches][branches].
  - **Check** — Closing `checkout` switches to `main` before removing its worktree. The Git branch remains inactive. Reactivation restores `Tax rules` without the pending plan review.

- [ ] **V09. Protect running refreshes and propagation on either side of a merge**
  - **Earlier** — In [Branches][branches], block closure, [deletion][spec-branch-deletion] and [merging][spec-branch-merging] into or out of a busy branch. Test a merge from active `checkout` to active `main` with either side busy.
  - **Review** — Group protections under “Protect work in progress” and link both workflows. In [blocked closure][spec-branch-closing], cover default `main`, propagation on `checkout` and refresh on `login`.
  - **Check** — Blocked closure or deletion keeps the branch and worktree active and work running. A blocked merge preserves both worktrees and the target history.

- [ ] **V10. Confirm discards before switching or starting a merge**
  - **Earlier** — In [Branches][branches], require confirmation before a merge, closure or deletion that would remove a modified worktree. Discard edits only on successful removal. In [closure][spec-branch-closing], keep `checkout` current while asking about `tax.md`.
  - **Review** — Add rows for successful and failed removal after confirmation.
  - **Check** — Declining leaves the current branch and edit intact. Confirming switches to `main` first. Success removes the worktree and edit but keeps the Git branch. Failure preserves the edit.

- [ ] **V11. Delete the local branch and its saved context**
  - **Earlier** — In [Branches][branches], prohibit closing or deleting the default branch. Distinguish closure from deletion. Cite the full guide in [deletion][spec-branch-deletion] and check Git’s branch and worktree lists.
  - **Review** — Compare a clean current `checkout` with an inactive one lacking a worktree. Give both a saved `Tax rules` tab.
  - **Check** — Switch to `main` first if `checkout` is current. Otherwise stay on `main`. Both cases remove the local branch, any separate worktree and the saved context.

- [ ] **V12. Cover deletion of a modified project checkout**
  - **Earlier** — In [deletion][spec-branch-deletion], ask about the uncommitted `tax.md` edit before switching away from current `checkout`.
  - **Review** — In [Branches][branches], cover deletion when inactive `checkout` occupies the project directory as well as when it is current. Link the activation rules for an inactive default (V06). Test decline, successful removal and failed removal for both starting states.
  - **Check** — Declining keeps the original checkout and edit. Success puts `main` in the project directory before deleting `checkout` and its edit. Failed removal after switching leaves the edit in the separate `checkout` worktree.

- [ ] **V13. Restrict merge targets**
  - **Review** — In [Branches][branches] and [merge eligibility][spec-branch-merging], allow an active or inactive source but require a different active target. Give inactive `checkout` a commit missing from active `main` and no worktree.
  - **Check** — Reject a merge from `main` into itself or into inactive `checkout`. Allow `checkout` into `main` without activating the source.

- [ ] **V14. Keep the default worktree when it is the merge source**
  - **Earlier** — In [merge scenarios][spec-branch-merging], merge default `main` into active `checkout` with a new commit and an uncommitted `cart.md` edit present only on `main`.
  - **Review** — Give both branches pending reviews. In [branch context][branch-context], clear only source reviews on merge success, even if cleanup fails.
  - **Check** — Only the commit reaches `checkout`, whose review stays pending. `main` remains active with its edit in the project directory and no discard prompt.

- [ ] **V15. Test a merge that would discard a source edit**
  - **Earlier** — In [merge scenarios][spec-branch-merging], give active `checkout` a committed `tax.md` change, an uncommitted `cart.md` edit and a pending review. Request confirmation about `cart.md` before merging.
  - **Review** — Start with active default `main` lacking both changes.
  - **Check** — Declining leaves both branches unchanged. A confirmed but failed merge preserves the active source, edit and review. Full success transfers only the committed change and removes the source worktree.

- [ ] **V16. Distinguish a failed merge from failed cleanup**
  - **Earlier** — In [Branches][branches] and [merge outcomes][spec-branch-merging], test a clean source with a committed `tax.md` edit and a pending review.
  - **Review** — Make `checkout` current and `main` active, clean and missing the edit. After success switch from the current source to the target regardless of cleanup.
  - **Check** — Merge failure preserves the active source worktree and review. Success makes `main` current with the edit and clears the source review. Successful cleanup leaves `checkout` inactive but available. Failed cleanup leaves it active.

- [ ] **V17. Recheck uncommitted edits on every cleanup retry**
  - **Earlier** — In [Branches][branches] and [cleanup retries][spec-branch-merging], fail worktree removal after a successful merge. Preserve the previously confirmed `cart.md` edit, add an `invoice.md` edit and ask about both on retry.
  - **Review** — Identify `checkout` as the active non-default source and cover cancellation alongside confirmation.
  - **Check** — Declining keeps both edits and the active branch. Confirming after fixing removal deletes the worktree and deactivates `checkout` without another merge or change to the history of `main`.

- [ ] **V18. Make the starting state of Git examples explicit**
  - **Review** — Name Speca and label the guide link “Branches” in [Git operations](product/version-control/git-operations.md). Start [the commit scenario](specification/version-control/committing-changes.md) with only two unstaged edits. Start [remote updates](specification/version-control/remote-updates.md) with a clean local `main` tracking `origin/main`. Both point to the same commit, one behind the remote repository.
  - **Check** — Staging and committing `tax.md` leaves `cart.md` uncommitted. Fetch advances only `origin/main`. Pull brings the incoming commit to local `main`.

## Change planning

- [ ] **P01. Require a requested change and a scope**
  - **Earlier** — Replace form labels in [change planning][planning] with the two required inputs. Add missing-input cases to [plan creation][spec-plan-creation].
  - **Review** — Define scope as the entities to cover. Include an attempt with both inputs missing.
  - **Check** — If either input is missing, no iteration starts. Requesting tax before payment for the checkout documentation starts one.

- [ ] **P02. Limit the first plan to the selected entities**
  - **Earlier** — Name the Planner throughout [change planning][planning]. Let the user decide whether to include outside dependencies.
  - **Review** — Link the Planner to agent roles. Describe the Markdown summary, proposed edits per file and flagged dependencies together. Use the same terms in [plan creation][spec-plan-creation].
  - **Check** — For a checkout documentation request, the first plan proposes changes to `cart.md` and `tax.md`. It flags `tax.ts` without editing it.

- [ ] **P03. Follow answers into the next proposal**
  - **Review** — Group questions alone, drafts with questions and ready plans in [change planning][planning]. In [proposal review][spec-plan-review], drop the redundant roles link and ask where a tax estimate belongs in the checkout documentation.
  - **Check** — Questions alone contain no edits. The next proposal puts the estimate in the cart for the suggested answer or below the delivery address for the user’s own answer.

- [ ] **P04. Apply feedback and a scope decision together**
  - **Review** — In [change planning][planning] and [draft review][spec-plan-review], combine an attached request to shorten `cart.md`, a request to add the rate to the summary and a decision about `tax.ts`.
  - **Check** — The user can compare each file’s original and proposed text. Either scope choice shortens the file and adds the rate to the summary. Only accepting the expansion adds `tax.ts` to the edits.

- [ ] **P05. Track a comment separately from its attachment**
  - **Earlier** — In [change planning][planning] and [plan comments](specification/changes/plan-comments.md), cover comments on the plan, original file or proposal. Detaching preserves the selection and comment.
  - **Review** — Create a Plan comments subsection under Reviewing proposals. Cite it from the scenario and make saving an edit to a detached comment an explicit step.
  - **Check** — Saving attaches the latest text to the next response. Deleting removes both the comment and its attachment.

- [ ] **P06. Keep plan history tied to its iteration**
  - **Review** — Lead [plan history in the guide][planning] with read-only access. Cite Plan comments (P05) in the [history scenarios](specification/changes/plan-history.md). Give iteration 1 a draft, `tax.md` proposal, tax question, submitted answer and attached comment.
  - **Check** — All five are visible in iteration 1. Iteration 2 accepts replies and omits the earlier comment. Approval archives both iterations locally for temporary review.

- [ ] **P07. Require a ready plan and no unsent feedback**
  - **Earlier** — Add an “Approving a plan” section to [change planning][planning]. Require all feedback to be sent or withdrawn. In [approval scenarios][spec-plan-approval], test a draft with questions and a ready plan with an unsent comment, revision request or scope change.
  - **Review** — Cite both the existing review section and the new approval section. Start with a request to edit `tax.md` in an unchanged workspace so the latest response can also be questions alone.
  - **Check** — Questions alone, drafts and unsent feedback all block approval. Detaching the only comment leaves a ready plan eligible and approval applies the edit.

- [ ] **P08. Compare approval inputs with the proposal**
  - **Earlier** — In [change planning][planning], record the version ID and current inputs of each entity the proposal would change, delete or remove a reference from. Include replacing a whole entity with one of its fields in [approval checks][spec-plan-approval].
  - **Review** — Link the version and freshness rules (D07) in place of the input list. Cite current inputs in the scenario. Propose edits to `login` and `checkout`. Keep `login` unchanged during review. Use `checkout` at `v4`, `intent` at `v2` and outside dependency `tax` at `v3` when planning, even though the last refresh used `v2`.
  - **Check** — Unchanged inputs apply both edits and leave `tax` at `v3`. Separately test each version advancing, adding `audience` at `v1`, removing `tax` or replacing it with `fees` or `tax.rate` at `v3`. Each difference restarts planning with neither edit applied.

- [ ] **P09. List the full impact of removing a field**
  - **Earlier** — In [change planning][planning] and [deletion review][spec-plan-review], list all affected entities and fields and the incoming references to remove per surviving file. Remove `legacy` from `Feature`, used only by `checkout` and `login`.
  - **Review** — Link the deletion rules beside file comparisons and in the scenario sources. Name both referring files, `cart.md` in scope with the definition and `tests.md` outside it.
  - **Check** — Both fields appear, including unreferenced `login.legacy`. The proposal identifies the `checkout.legacy` reference to remove in each file.

- [ ] **P10. Show descendants before deleting a collection**
  - **Earlier** — Add a second [deletion review case][spec-plan-review] for deleting `features` containing `login` and its child `login-spec`. Outside the scope, `tests.md` refers to `login-spec.body`.
  - **Check** — The plan lists all three entities, `login.limitations`, `login-spec.body` and the reference to remove from `tests.md`.

- [ ] **P11. Recheck field deletion when approving a plan**
  - **Earlier** — Recalculate deletion impact at [plan approval][planning]. In the [approval table][spec-plan-approval], start with a ready plan removing `Feature.legacy` from its only instance, `checkout`, cleaning up its sole reference in `cart.md` and editing `tax.md`.
  - **Review** — Put `cart.md` outside scope. Include reviewed reference removals when applying the plan.
  - **Check** — Unchanged inputs apply all three edits without another prompt. Separately test an unrelated edit in `cart.md`, a new outside reference in `tests.md` and another `Feature` with `login.legacy` populated. Each restarts planning and preserves all files, values and references.

- [ ] **P12. Recheck the subtree at approval**
  - **Earlier** — Add a [subtree approval case][spec-plan-approval] for a ready plan deleting `features` and its only child `login`. Add `login-spec` beneath it while existing versions and dependencies stay unchanged.
  - **Review** — Use a table to compare the new descendant with an edited child and an unchanged tree.
  - **Check** — Either change preserves the full tree and restarts planning. With no change, approval removes both entities without another prompt.

## Entity refresh

- [ ] **R01. Describe what starts a refresh and what the Refresher receives**
  - **Earlier** — Name the Refresher in [entity refresh][entity-refresh], link its role and connect comments to the context list.
  - **Review** — Link to entity validity and propagation. Cover direct and propagated starts. List the type definition, type-specific and generic instructions, optional parent, brief, open comments, dependencies, full content and children’s briefs and dependencies. Fold proposed edits and validation into Context. In [refresh scenarios][spec-entity-refresh], start with the user’s request and replace the roles citation with validity and field changes.
  - **Check** — An unset field that makes an entity invalid prevents refresh. For valid `checkout`, the Refresher can propose a local tax example, revise the brief and dependencies of `tax-spec`, replace `legacy-spec` with `tax-tests` and validate the changes.

- [ ] **R02. Resolve comments as a group**
  - **Earlier** — In [refresh comments][entity-refresh], group comments on the whole entity together and create a separate group per field. In [the whole-entity scenario][spec-refresh-comments], start with an existing tax example and requests to verify the example and check rounding.
  - **Review** — Hide a group only when the Refresher has verified every request in it at the end of an attempt.
  - **Check** — Failure before checking rounding keeps both comments visible and sends both to the retry. Satisfying both hides them together.

- [ ] **R03. Discard failed edits without losing field feedback**
  - **Earlier** — In [the field scenario][spec-refresh-comments], start with 5% tax. Prepare 7% and an example to satisfy two tax comments. Verify the requested USD currency is already present, then fail while estimating delivery.
  - **Review** — In [the comments rule][entity-refresh], cover both discarded edits and conflict resolutions. Discard pending edits on failure. Reopen the entire group if discarding an edit or resolving a conflict leaves a request unmet. Carry only open groups into the next attempt.
  - **Check** — The retry reads 5% and receives the two tax comments plus the shipping request. The currency comment stays hidden.

- [ ] **R04. Report one result before approval**
  - **Earlier** — In [the result rules][entity-refresh], name the Refresher and distinguish prepared edits from applied edits.
  - **Review** — Place Result before Approval. Call one run an attempt. In [result scenarios][spec-refresh-results], cite the full guide and combine a brief requiring an example, a 7% rule and a comment requesting whole-cent rounding.
  - **Check** — After verifying all three requirements, `success(summary)` reports validation and describes the proposed rate correction or explains why the original example needed no edit.

- [ ] **R05. Preserve the last successful state on error**
  - **Earlier** — In [error reporting][entity-refresh] and [the failed test run][spec-refresh-results], propose a tax example against `tax-rules` at `v4` after a completed refresh at `v3`. Fail to start the rounding tests.
  - **Review** — Group the failure reason, prepared edits and unfinished checks in `error(details)`. For contradictions, identify the entities and conflicting requirements. For missing information ask the user the necessary question, such as which region applies.
  - **Check** — The test error names the startup failure, proposed edit and unfinished rounding check. The worktree keeps the original example and the record stays at `v3`.

- [ ] **R06. Apply standalone edits only after approval**
  - **Earlier** — In [refresh approval][entity-refresh], require final validation against current entity types and graph constraints, including any conflict resolutions. Report a violation and apply none of the edits under review.
  - **Review** — Separate user approval of a standalone result from iteration approval in propagation. In [the valid edit case][spec-refresh-approval], propose changing `tax.md` on the `checkout` branch from 5% to 7%.
  - **Check** — Success leaves 5% in the worktree and a proposal awaiting review. Approval writes 7% to that branch.

- [ ] **R07. Record the inputs actually checked, including when no edit is needed**
  - **Earlier** — Rename Dependency versions to Recorded versions in [entity refresh][entity-refresh]. Include brief fields and dependency versions. Link [freshness][dependencies] to that section and cite freshness in [the input-change scenario][spec-entity-refresh].
  - **Review** — Make approval the completion point. Start with `tax-rules` recorded at `v4`. Verify `intent` at `v2` and `tax-rules` at `v5` without proposing edits. Hold other inputs fixed and leave no open comments.
  - **Check** — Before approval the record stays at `v4` and the entity stays outdated. Approval records `v5`. It is fresh only if neither `intent` nor `tax-rules` advanced during review.

- [ ] **R08. Reject cycles and overlapping references at approval**
  - **Earlier** — Replace the propagation source with graph constraints in [approval scenarios][spec-refresh-approval]. Have a refresh of `features` make `checkout` depend on `checkout-tests`, which already depends on it. Separately, merge a proposed `tax.rate` reference and a disk reference to all of `tax`, with an unrelated content edit and no Verify run.
  - **Check** — The first error names both ends of the cycle and leaves the dependency absent. The second identifies the overlap, retains only the disk reference and leaves the content edit unapplied.

- [ ] **R09. Recheck a confirmed deletion during refresh approval**
  - **Review** — Cite deletion rules in [refresh approval][spec-refresh-approval]. Let `features` use **Ask first**. Confirm deleting its child `login` while keeping the reference from `release-notes`.
  - **Check** — Approval reports that the reference would break. The child remains and the reference still opens it.

- [ ] **R10. Reject an edit using a field’s previous name**
  - **Earlier** — Cite field changes in [refresh approval][spec-refresh-approval]. Propose changing `login.owner` from Payments to Orders. Rename the Feature field to `maintainer` during review.
  - **Review** — Show the new name on disk and attempt approval with the old field still in the proposal.
  - **Check** — Approval reports a type mismatch. The value of `maintainer` stays Payments and `owner` stays absent.

- [ ] **R11. Specify the content retained by each conflict resolution**
  - **Earlier** — In [approval conflicts][entity-refresh], compare each file against the Refresher’s input. Pause the affected file for comparison and remove the editor layout detail.
  - **Review** — Cite the full guide in [conflict scenarios][spec-refresh-conflicts]. Start with 5% in `tax.md`, a proposal of 6% with an example and a disk version of 7% with a new note. Keep the disk version pending resolution.
  - **Check** — Approving either version keeps its rate and accompanying text. A manual merge combines 7% with the example. An AI-assisted merge combines 6% with the note.

- [ ] **R12. Reopen feedback lost in an approved conflict resolution**
  - **Earlier** — In [the conflict scenario][spec-refresh-conflicts], request a 7% rate and a rounding example on `checkout.tax`. Satisfy both in the proposal but keep the disk version with only the rate. Cite freshness and propagation.
  - **Review** — Make this the last approval in an iteration. Give `checkout` fresh, valid dependencies and a waiting dependent, `receipt`.
  - **Check** — Both comments reopen. The next iteration retries outdated `checkout` with both requests while `receipt` still waits.

- [ ] **R13. Keep Verify optional after a merge**
  - **Earlier** — In [approval conflicts][entity-refresh] and [propagation after a merge][spec-refresh-conflicts], allow approval without Verify or with unresolved findings. Use a valid merge, current inputs and the requested rounding example in both versions.
  - **Review** — Check the rate the dependent reads once it is ready to refresh.
  - **Check** — After the last approval, the comment stays hidden and `checkout` is fresh. The refresh of `receipt` reads 7% when Verify was skipped or 6% when the user kept that rate despite a warning requiring 7%.

- [ ] **R14. Separate a failed attempt from blocked approval**
  - **Review** — In [retry rules][entity-refresh] and [retry scenarios][spec-refresh-retry], use “attempt” for a single refresh and cite the full guide. Distinguish tests failing to run from validation blocking approval.
  - **Check** — The user can inspect an error and retry a failed check. After a blocked approval, **Ask first** waits for the user and **Act independently** starts a new attempt automatically.

- [ ] **R15. Carry a dropped request into the next attempt**
  - **Review** — Add a [retry scenario][spec-refresh-retry] where `checkout` last used `tax` at `v2`. A proposal using `v3` adds a requested rounding example, but a separate edit in it creates a cycle.
  - **Check** — The retry starts from the unchanged worktree, receives the request again and still shows `v2` as the recorded dependency.

## Change propagation

- [ ] **G01. Separate outdated entities from those ready to refresh**
  - **Earlier** — Link [propagation][propagation] and [readiness][spec-propagation-readiness] to freshness instead of repeating the triggers. Require the outdated entity itself to be valid. Include `invoice` with an open comment and an unset field.
  - **Review** — Introduce inspection before propagation. Cite entity validity and add an already fresh `shipping`. Give all six entities valid, fresh dependencies.
  - **Check** — Only `checkout` (new parent content version), `cart` (edited brief), `receipt` (added dependency) and `tax` (open comment) are ready. Exclude both `invoice` and `shipping`.

- [ ] **G02. Restore readiness after a type change**
  - **Review** — Cite required dependencies and field changes in [readiness][spec-propagation-readiness]. Start with `checkout` fresh against `Feature` at `v1`. A valid, fresh `v2` adds a required `owner` content field. Keep other dependencies unchanged.
  - **Check** — The new definition makes `checkout` outdated. An unset owner blocks refresh until the user sets `checkout.owner` to `Payments`.

- [ ] **G03. Wait for unfinished refreshes across the dependency chain**
  - **Review** — In [propagation][propagation] and [readiness][spec-propagation-readiness], give a valid `receipt` an open comment. Make it depend on `checkout`, which depends on `tax`. Vary one condition per row.
  - **Check** — Both dependencies must be valid and fresh. An invalid but fresh dependency or a valid but outdated one blocks `receipt` at either depth. A fresh `tax` awaiting approval also blocks it.

- [ ] **G04. Prevent concurrent refreshes of one entity**
  - **Review** — Extend [propagation][propagation] to wait for the entity’s own unfinished refresh. In [readiness][spec-propagation-readiness], start propagation during a standalone refresh of `checkout` after a brief edit.
  - **Check** — Ready `invoice` joins the first iteration. The existing `checkout` attempt continues without a duplicate.

- [ ] **G05. Wait for all approvals before starting another iteration**
  - **Review** — In [propagation][propagation] and [dependency order][spec-change-propagation], have the user start propagation after a direct edit or approved plan changes `tax`. Include every ready entity at the start of the iteration. Give `checkout` and `invoice` **Ask first**. Make `receipt` depend on `checkout`.
  - **Check** — Approving `checkout` makes it fresh but leaves `receipt` waiting. Applying the remaining approved `invoice` edits starts the next iteration automatically. Finish only when all affected entities are fresh and all requested comment edits have been applied.

- [ ] **G06. Retry a failed refresh in the same iteration**
  - **Review** — Add the retry rule to [propagation][propagation] and cite refresh retries in the [failure scenario][spec-change-propagation]. Let the tests fail to start for `checkout` under **Ask first**. Restore the runner and retry.
  - **Check** — The agent explains the failure and approval waits. The worktree keeps the earlier `tax.md` edits. After success, the user reviews the new `checkout` proposal alongside the original pending `invoice` edits.

- [ ] **G07. Choose the approver using every participant**
  - **Review** — In [iteration approval rules][propagation], link autonomy and include every participant, even those without edits. In the [approval table][spec-iteration-approval], start after all refreshes succeed and before any edit applies.
  - **Check** — With both entities on **Act independently**, Speca automatically applies valid conflict-free edits or completes an unchanged iteration. An unresolved conflict keeps it open. Any **Ask first** participant allows the user to request revisions or approve separately or together. If only `invoice` asks, edits solely to `checkout` still need approval.

- [ ] **G08. Approve an iteration with no edits**
  - **Review** — Add an [approval scenario][spec-iteration-approval] where `checkout` and `invoice` already satisfy the new tax rules and only `invoice` uses **Ask first**.
  - **Check** — After the last success the iteration still awaits approval. Approving the iteration completes it and records the dependency versions checked for both entities.

- [ ] **G09. Validate combined edits and retry only proposals causing the cycle**
  - **Earlier** — In [propagation][propagation], link to refresh approval and retry rules. Validate selected proposals against the current worktree, including earlier approvals. Check all pending edits together for automatic or bulk approval. In [iteration approval][spec-iteration-approval], have the `checkout` and `invoice` refreshes propose reciprocal dependencies between `checkout-tests` and `invoice-tests` alongside an unrelated `shipping.md` edit.
  - **Review** — Cite graph constraints and the full refresh guide in place of separate approval and retry links. Make each proposal valid alone at the start of review. A failed approval identifies the cycle, adds no dependencies and keeps the iteration open with `shipping.md` unchanged and its edit pending.
  - **Check** — For a joint failure, retry only `checkout` and `invoice`. The user retries both under **Ask first** and Speca retries both under **Act independently**. If only `invoice` uses **Ask first**, the user retries it and Speca retries `checkout`. With both on **Ask first** and `checkout` already approved, preserve its dependency and retry only `invoice`.

- [ ] **G10. Distinguish approved and pending revisions in history**
  - **Review** — Split the combined row in [iteration history](specification/changes/iteration-history.md) into completed and current iterations on the `checkout` branch. Keep a separate row for upcoming work.
  - **Check** — Show a successful `tax` refresh and user-approved change from 5% to 7%, a proposed 7% update to `invoice` awaiting approval and `receipt` waiting for `invoice`.

## Documentation indexes

- [ ] **I01. Standardize the two top-level indexes**
  - **Review** — Use one linked child followed by an em dash and a short description in [Product](product/README.md) and [Specification](specification/README.md). Mention the agent engine and roles, directory migration, and the sequence of planning, refresh and propagation.
  - **Check** — Each immediate child appears once. Keep the specification schema intact.

- [ ] **I02. Make workspace, agent and entity topics easier to find**
  - **Earlier** — Add the missing period after OpenAI Codex in [Agents](product/agents/README.md).
  - **Review** — Use the style from I01 for agent roles, [workspace](product/workspace/README.md) and [entities](product/entities/README.md). Include the root brief and package settings under Configuration, and graph constraints and freshness under Dependencies. In [entity scenarios](specification/entities/README.md), use “Child moves” and cover freshness at creation and after refresh.
  - **Check** — The roles entry names responsibilities. The workspace index covers setup and editing. The entity index lists deletion under Dependencies.

- [ ] **I03. Put prerequisites before dependent workflows**
  - **Review** — In [entity types](product/entity-types/README.md), put default types and paths before definitions. Mention field changes, type removal and package updates. In [changes](product/changes/README.md), put refresh before propagation and include conflicts and retries.
  - **Check** — Keep creation before installation and planning before refresh. Use the same link and description style as I01.

- [ ] **I04. Distinguish branch activity, saved context and local edits**
  - **Review** — In [version control](product/version-control/README.md), distinguish selection and worktrees, tabs and agent sessions, pending reviews and external Git changes. In [branch scenarios](specification/version-control/README.md), include the first commit and name conflicts for creation.
  - **Check** — The closure description distinguishes saved tabs, uncommitted changes and blocked closure.

[entity-refresh]: product/changes/entity-refresh.md
[planning]: product/changes/planning.md
[propagation]: product/changes/propagation.md
[dependencies]: product/entities/dependencies.md
[operations]: product/entities/operations.md
[structure]: product/entities/structure.md
[bootstrap]: product/entity-types/bootstrap.md
[creation]: product/entity-types/creation.md
[definition]: product/entity-types/definition.md
[installation]: product/entity-types/installation.md
[branch-context]: product/version-control/branch-context.md
[branches]: product/version-control/branches.md
[configuration]: product/workspace/configuration.md
[spec-change-propagation]: specification/changes/change-propagation.md
[spec-entity-refresh]: specification/changes/entity-refresh.md
[spec-iteration-approval]: specification/changes/iteration-approval.md
[spec-plan-approval]: specification/changes/plan-approval.md
[spec-plan-creation]: specification/changes/plan-creation.md
[spec-plan-review]: specification/changes/plan-review.md
[spec-propagation-readiness]: specification/changes/propagation-readiness.md
[spec-refresh-approval]: specification/changes/refresh-approval.md
[spec-refresh-comments]: specification/changes/refresh-comments.md
[spec-refresh-conflicts]: specification/changes/refresh-conflicts.md
[spec-refresh-results]: specification/changes/refresh-results.md
[spec-refresh-retry]: specification/changes/refresh-retry.md
[spec-dependency-editing]: specification/entities/dependency-editing.md
[spec-entity-deletion]: specification/entities/entity-deletion.md
[spec-freshness]: specification/entities/freshness.md
[spec-field-removal]: specification/entity-types/field-removal.md
[spec-package-installation]: specification/entity-types/package-installation.md
[spec-branch-activation]: specification/version-control/branch-activation.md
[spec-branch-closing]: specification/version-control/branch-closing.md
[spec-branch-deletion]: specification/version-control/branch-deletion.md
[spec-branch-merging]: specification/version-control/branch-merging.md
[spec-workspace-setup]: specification/workspace/workspace-setup.md
