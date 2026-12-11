# Documentation changes

The revisions cover 24 product pages and 52 specification pages. The 58 capabilities now have 120 acceptance scenarios, up from 111.

## Documentation indexes

### Standardize the product and specification indexes

- **Category** — Structural improvement
- **Before** — Index entries mixed short labels with full sentences, and some descriptions left out topics covered on the linked pages.
- **After** — Each entry pairs a link with a short description. The product indexes put default types before custom definitions and entity refresh before propagation.
- **Reason** — Help readers locate setup, examples, deletion rules, package updates, and refresh retries from the relevant directory.
- **Files**
  - [Product index](product/README.md)
  - [Specification index](specification/README.md)
  - [Agent index](product/agents/README.md)
  - [Workspace index](product/workspace/README.md)
  - [Entity index](product/entities/README.md)
  - [Entity type index](product/entity-types/README.md)
  - [Version control index](product/version-control/README.md)
  - [Change workflow index](product/changes/README.md)

## Workspace and agents

### Bring first-time setup into workspace configuration

- **Category** — Structural improvement
- **Before** — The default types page described Git initialization, root brief creation, and root autonomy. The workspace page mentioned only installed package settings.
- **After** — Workspace configuration now covers the Git repository, setup, and `.speca/` settings for default types and installed packages. The setup specification links there.
- **Reason** — Give readers one place to check what opening a directory will create.
- **Files**
  - [Workspace configuration](product/workspace/configuration.md)
  - [Default entity types](product/entity-types/bootstrap.md)
  - [Workspace setup sources](specification/workspace/workspace-setup.md#sources)

### Check setup against existing files and Git history

- **Category** — Missing scenario
- **Before** — Setup covered an empty directory and an existing repository with a conflicting root brief.
- **After** — New cases cover a directory containing a draft, a repository with a commit, and reopening a configured workspace. A directory with only a root brief now tests that Git initialization precedes the conflict report.
- **Reason** — Check that setup preserves existing work and recognizes a brief it created earlier.
- **Files**
  - [Setup scenarios](specification/workspace/workspace-setup.md#scenarios)

### Tie workspace tabs to the current branch

- **Category** — Terminology correction
- **Before** — Navigation associated tabs with the selected branch, which could be inactive.
- **After** — Navigation ties tabs to the current branch, groups dependency browsing with entity inspection, and links to freshness. The direct editing scenario cites only navigation.
- **Reason** — Make it clear which branch owns open work when the user inspects another branch’s history.
- **Files**
  - [Workspace navigation](product/workspace/navigation.md)
  - [Direct editing](specification/workspace/direct-editing.md)

### Identify what the Explorer and Refresher do

- **Category** — Requirement clarification
- **Before** — The project question scenario assumed the agent engine, and the Refresher description implied it applied edits itself.
- **After** — The scenario checks that OpenAI Codex handles the question as the Explorer. The role descriptions distinguish inspecting the project from proposing and checking edits.
- **Reason** — Make the expected agent and its responsibility explicit.
- **Files**
  - [Agent roles](product/agents/roles.md)
  - [Project questions](specification/workspace/project-questions.md)

## Entities

### Trace agent autonomy through descendants

- **Category** — Missing scenario
- **Before** — The scenario checked one child’s override and its sibling.
- **After** — The shorter overview separates metadata from the user’s autonomy choice. The scenario follows the parent’s setting and a child’s override through two generations.
- **Reason** — A sibling and a grandchild can inherit different settings.
- **Files**
  - [Identity and metadata](product/entities/structure.md#identity-and-metadata)
  - [Setting agent autonomy](specification/entities/agent-autonomy.md)

### Check child identity from creation through later changes

- **Category** — Structural improvement
- **Before** — Creation and retyping used different children, and the rename check named no revisions.
- **After** — The creation scenario cites the applicable rules, lists both children, and checks the new child’s type before and after attempted retyping. The rename check names both surviving revisions.
- **Reason** — Reviewers can follow the same child and verify its history.
- **Files**
  - [Creating a child entity](specification/entities/child-creation.md)
  - [Renaming a child](specification/entities/child-renaming.md)

### Check field references and freshness after a move

- **Category** — Missing scenario
- **Before** — The move scenario omitted field references and freshness.
- **After** — The scenario links to the graph and freshness rules. It verifies that a field reference survives and that replacing the parent dependency makes a fresh child outdated.
- **Reason** — Moving a child preserves its identity while changing an input.
- **Files**
  - [Moving a child to another parent](specification/entities/child-moving.md)

### Consolidate default operations and integration examples

- **Category** — Structural improvement
- **Before** — Related inspection and reading operations occupied separate bullets, and the child edit example left the parent unnamed.
- **After** — The API guide groups related operations and pairs integration examples with their file mappings. The example names the parent’s agent and the child’s edit operation.
- **Reason** — Readers can identify which entity supplies the operation an agent uses.
- **Files**
  - [Entity operations](product/entities/operations.md)
  - [Using type-specific operations](specification/entities/entity-operations.md)

### Keep brief permissions in one place

- **Category** — Duplication removal
- **Before** — The brief description repeated agent operations and described every brief in terms of a parent.
- **After** — The revised brief section links to default operations and singles out the root agent’s permission. The scenarios use “root brief” consistently, name the agents, and show the edited text.
- **Reason** — The root has no parent and its agent has a separate editing permission.
- **Files**
  - [Brief](product/entities/structure.md#brief)
  - [Default operations](product/entities/operations.md#default-operations)
  - [Editing an entity’s brief](specification/entities/brief-editing.md)

### Check parent versions after child edits

- **Category** — Missing scenario
- **Before** — The content rule restated the effect of dependency edits and left child changes untested.
- **After** — One rule covers committed and uncommitted content. The agent checks brief versions through the parent and verifies that adding a child or editing its brief preserves the parent’s IDs.
- **Reason** — A child can change without revising the parent’s content.
- **Files**
  - [Version ID](product/entities/structure.md#version-id)
  - [Tracking entity revisions](specification/entities/version-tracking.md)

### Distinguish recorded entity and field versions

- **Category** — Requirement clarification
- **Before** — The examples left parent and type versions unspecified and showed agents editing only field references.
- **After** — The examples distinguish a field’s recorded version, its current version, and its owner’s version. Scenarios give the parent and type distinct versions and show the parent’s and child’s agents adding and removing references.
- **Reason** — A field’s version can differ from both its earlier version and the owning entity’s version.
- **Files**
  - [Entity dependencies](product/entities/dependencies.md)
  - [Editing dependency references](specification/entities/dependency-editing.md)

### Validate the complete dependency list

- **Category** — Requirement clarification
- **Before** — The validity rule considered individual dependencies and scattered the constraints across sections.
- **After** — The graph rules group required references, allowed targets, and cycle checks through field owners. The table identifies field owners and tests parent overlap, field self-reference, and a parent referencing its child.
- **Reason** — A reference can resolve successfully and still conflict with another dependency.
- **Files**
  - [Entity structure](product/entities/structure.md)
  - [Graph constraints](product/entities/dependencies.md#graph-constraints)
  - [Validating dependency references](specification/entities/dependency-validation.md)

### Specify what happens when a dependency edit fails

- **Category** — Missing scenario
- **Before** — Validation classified invalid references without specifying what a direct edit saved.
- **After** — The rule now matches the mockup’s handling of invalid edits. Speca reports the problem and keeps the previous list. Scenarios cover removing required dependencies and adding a field already covered by a whole-entity reference.
- **Reason** — Reviewers need to verify both the error and the saved state.
- **Files**
  - [Dependency editing rules](product/entities/dependencies.md#entity-dependencies)
  - [Required dependencies](specification/entities/dependency-editing.md#inspect-a-new-childs-dependencies)
  - [Overlapping targets](specification/entities/dependency-editing.md#reject-overlapping-targets-in-a-direct-edit)

### Separate deletion confirmation from reference cleanup

- **Category** — Inconsistency fix
- **Before** — The scenario combined permission to delete with the cleanup decision and omitted cancellation.
- **After** — The rules distinguish direct and cascading deletion, link type restrictions, and explain when unresolved references block refresh approval. Separate tables check the requester and parent setting, then cancellation, cleanup, and invalid dependents.
- **Reason** — A confirmation decision determines whether deletion proceeds and what survives.
- **Files**
  - [Deleting an entity or content field](product/entities/dependencies.md#deleting-an-entity-or-content-field)
  - [Deleting an entity](specification/entities/entity-deletion.md)

### Compare current inputs with the recorded versions

- **Category** — Missing scenario
- **Before** — The table omitted edits to the entity itself, whole-entity dependencies, added references, and comment locations.
- **After** — The rule groups brief fields and dependency targets with their current versions. The table starts with a fresh entity, adds those cases, and names both fields in a reference change with matching versions.
- **Reason** — Reviewers can distinguish changes that require a refresh from those that leave the entity fresh.
- **Files**
  - [Freshness](product/entities/dependencies.md#freshness)
  - [Checking entity freshness](specification/entities/freshness.md)

### Align the entity specification index with its scenarios

- **Category** — Terminology correction
- **Before** — The move link used a different naming pattern, and the freshness description mentioned only the last refresh.
- **After** — The index uses “Child moves” and identifies both creation and refresh as comparison points.
- **Reason** — Readers can find the checks for entities that have never refreshed.
- **Files**
  - [Entity specification index](specification/entities/README.md)

### Check the replacement before deleting a directory

- **Category** — Requirement clarification
- **Before** — The migration example copied the specification and proceeded to deletion without checking the parent, incoming references, or migrated content.
- **After** — The example assumes no outside references, checks that the parent accepts the new collection, and verifies the copy before confirming deletion. It links to type creation and deletion, then groups the final rename and commit.
- **Reason** — Expose assumptions that could leave a broken reference or an incomplete replacement.
- **Files**
  - [Feature directory migration](product/examples.md)

## Entity types

### Check default types and repository exceptions

- **Category** — Missing scenario
- **Before** — The repository tree repeated the path rules, and the scenario checked only a newly configured repository.
- **After** — The default list replaces the tree with links to type definitions and the root brief. The scenario checks package and subtype availability and excludes the `entity_types/` directory and its definitions from ordinary file classification.
- **Reason** — The defaults apply to every workspace.
- **Files**
  - [Default entity types](product/entity-types/bootstrap.md#default-entity-types)
  - [Assigning default entity types](specification/entity-types/default-type-assignment.md)

### Condense the type definition and examples

- **Category** — Duplication removal
- **Before** — A list repeated the introduction, and a four-step example repeated the field rules.
- **After** — The introduction links fields to entity structure and distinguishes type-specific actions from default operations. A table compares the fields and children of `Feature` and `Code directory`, followed by the code integration example.
- **Reason** — Readers can compare the two types without replaying field changes.
- **Files**
  - [Entity type definition](product/entity-types/definition.md)

### Show how local packages use other types

- **Category** — Requirement clarification
- **Before** — The scenario said a local definition could use types from two packages without using either.
- **After** — The instructions link local packages to their definitions and explain when each type becomes available. The scenario gives `Feature` an `Article` child type from a local package and a `Mockup` child type from Git.
- **Reason** — The allowed child types show whether both dependencies work.
- **Files**
  - [Creating entity type packages](product/entity-types/creation.md)
  - [Creating a local package](specification/entity-types/package-creation.md)

### Test each field and child definition separately

- **Category** — Missing scenario
- **Before** — The UI instructions omitted child selection, and several test rows combined different field types.
- **After** — The instructions clarify the shared UI and SDK format, allowed children, arrays, and maps. The table names prerequisite types, separates field inputs, restricts selections to listed options, and adds a field of type `Region` and a named child.
- **Reason** — Each row now tests one definition and its effect.
- **Files**
  - [Defining an entity type](product/entity-types/creation.md#define-an-entity-type)
  - [Operations from fields and children](specification/entity-types/type-definition.md)

### Cover required fields and verify renames

- **Category** — Missing scenario
- **Before** — The addition scenario covered only an optional field, and the rename example left the field kind unspecified.
- **After** — The rules name both field kinds, and the scenarios restore validity by filling a required brief field or explicitly leaving an optional content field empty. Renaming `owner` to `maintainer` checks both values, the incoming reference, and removal of the old name.
- **Reason** — A field reference must target a content field.
- **Files**
  - [Field changes](product/entity-types/definition.md#field-changes)
  - [Adding a field](specification/entity-types/field-addition.md)
  - [Renaming a field](specification/entity-types/field-renaming.md)

### Compare reference handling after field removal

- **Category** — Duplication removal
- **Before** — Separate scenarios covered default cleanup and keeping an unresolved reference.
- **After** — One scenario checks both entities before and after confirmation and preserves unrelated references in both cases. A table compares the affected reference, and the sources now include entity validity rules.
- **Reason** — The same checks now apply to both choices.
- **Files**
  - [Removing a content field](specification/entity-types/field-removal.md)

### Check validity when removing a selection option

- **Category** — Missing scenario
- **Before** — The scenario omitted the state before confirmation and the effect on entities using another option.
- **After** — The cases name both statuses, keep `draft` available until confirmation, and check that `checkout` remains valid. The unused case checks that Speca skips confirmation.
- **Reason** — Only entities that used the option should become invalid.
- **Files**
  - [Removing a selection option](specification/entity-types/selection-option-removal.md)

### Check all uses before deleting a type

- **Category** — Missing scenario
- **Before** — Local removal tests covered only an instance and a field type.
- **After** — The rule explicitly preserves references on blocked deletion. The cases add allowed child types, direct references, and confirmed removal of an unused type while keeping the other type available.
- **Reason** — A definition can still be in use without any instances.
- **Files**
  - [Removing a type](product/entity-types/definition.md#removing-a-type)
  - [Removing a local definition](specification/entity-types/type-removal.md)

### Cover both ways to share a package

- **Category** — Missing scenario
- **Before** — The sharing scenario covered only the workspace repository.
- **After** — The instructions put dependency checks before committing and pushing. The scenario checks what collaborators with read access can retrieve from a workspace or dedicated package repository.
- **Reason** — Both repository choices support sharing.
- **Files**
  - [Sharing a package](product/entity-types/creation.md#share-a-package)
  - [Publishing a committed package](specification/entity-types/package-sharing.md)

### Separate installation, dependency checks, and updates

- **Category** — Structural improvement
- **Before** — Update checks interrupted installation instructions, and the marketplace table left one dependency location ambiguous.
- **After** — The guide separates source selection, installation from `HEAD`, automatic dependency installation, and update rejection. The scenarios cover every combination of direct and indirect dependency locations and keep other types in each package during the rejected update.
- **Reason** — The cases isolate repository restrictions from attempts to remove a type in use.
- **Files**
  - [Installing entity type packages](product/entity-types/installation.md)
  - [Package installation and updates](specification/entity-types/package-installation.md)

## Version control

### Distinguish the current branch from a selection

- **Category** — Terminology correction
- **Before** — The guide used “selected” for both inspecting a branch and switching to it.
- **After** — The guide defines worktrees and distinguishes active branches from the current branch. Scenarios name the current branch and check that inspecting history leaves it unchanged and creates no worktree.
- **Reason** — A user can inspect history while working on a different branch.
- **Files**
  - [Branch terminology](product/version-control/branches.md#branches)
  - [Switching between active branches](specification/version-control/branch-switching.md)
  - [Inspecting an inactive branch](specification/version-control/branch-activation.md#inspect-an-inactive-branch-before-activating-it)

### Group repository opening rules

- **Category** — Structural improvement
- **Before** — The opening and default branch scenarios linked to the entire branch guide.
- **After** — Both link to a dedicated section. The opening case checks that a non-default checkout stays in place, and the saved-choice case uses consistent apostrophes.
- **Reason** — The default branch can differ from the branch checked out when Speca opens.
- **Files**
  - [Opening a repository](product/version-control/branches.md#open-a-repository)
  - [Choosing the default branch](specification/version-control/default-branch-selection.md)
  - [Initial selection](specification/version-control/repository-opening.md)

### Account for worktrees removed outside Speca

- **Category** — Inconsistency fix
- **Before** — Active branches persisted across restarts without an explicit exception for missing worktrees.
- **After** — The guide links restart behavior to external changes. Tests remove a worktree in the terminal and check branch availability and activity during use and at startup.
- **Reason** — A saved active state can become stale while Speca is closed.
- **Files**
  - [Branch persistence](product/version-control/branches.md)
  - [Detecting external Git changes](specification/version-control/external-changes.md)

### Check branch creation before and after the first commit

- **Category** — Missing scenario
- **Before** — The first commit limited activation, while creation tests covered only a name conflict.
- **After** — The creation rule and index now cover the first commit. Tests check that an early attempt creates neither branch nor worktree and a name conflict leaves an inactive branch without a worktree.
- **Reason** — Both cases could otherwise create an unexpected worktree.
- **Files**
  - [Creating a branch](product/version-control/branches.md#create-a-branch)
  - [Branch creation scenarios](specification/version-control/branch-creation.md)
  - [Version control index](specification/version-control/README.md)

### Cover both activation choices and worktree reuse

- **Category** — Missing scenario
- **Before** — The clean checkout case activated only the default branch, and the retry case referred to unspecified tabs.
- **After** — The guide separates clean and modified checkouts. Tests use `checkout` consistently, cover both choices, check which branch becomes current after preparation or retry, and verify reuse with the saved `Tax rules` tab.
- **Reason** — Worktree reuse and tab restoration need an identifiable starting state.
- **Files**
  - [Selecting or activating a branch](product/version-control/branches.md#select-or-activate-an-existing-git-branch)
  - [Branch activation scenarios](specification/version-control/branch-activation.md)

### Separate saved tabs from pending reviews

- **Category** — Requirement clarification
- **Before** — The context rules mixed tab restoration with review and session behavior.
- **After** — The guide groups tab and session rules by action. Tests check that reopening restores tabs without a pending plan review and a successful merge clears only source reviews even if cleanup fails.
- **Reason** — Reviews and saved tabs have different lifetimes.
- **Files**
  - [Branch context](product/version-control/branch-context.md)
  - [Reopening a closed branch](specification/version-control/branch-closing.md#close-the-current-branch)
  - [Keeping the default worktree](specification/version-control/branch-merging.md#keep-the-default-branchs-worktree)

### Check branch closure with work in progress

- **Category** — Missing scenario
- **Before** — The closure case covered declining a discard, and the index called retained state “saved work.”
- **After** — A shared protection section links to propagation and refresh. The index distinguishes tabs from edits, and tests check that blocked closure leaves operations running, switching awaits confirmation, and failed removal preserves edits.
- **Reason** — An edit should disappear only when removal succeeds.
- **Files**
  - [Protecting work in progress](product/version-control/branches.md#protect-work-in-progress)
  - [Branch closure](specification/version-control/branch-closing.md)
  - [Closure index entry](specification/version-control/README.md#version-control)

### Cover deletion from each checkout state

- **Category** — Requirement clarification
- **Before** — Deletion tests assumed the current branch had a separate worktree.
- **After** — The guide applies default branch activation when deleting an inactive checkout in the project directory. Scenarios also cover deletion without a worktree, confirmation before switching, and preserved edits after cancellation or failed removal.
- **Reason** — The project directory can hold an inactive branch with uncommitted changes.
- **Files**
  - [Closing or deleting a branch](product/version-control/branches.md#close-or-delete-a-branch)
  - [Deleting a branch](specification/version-control/branch-deletion.md)

### Define merge eligibility and the current branch after a merge

- **Category** — Requirement clarification
- **Before** — The merge rules omitted target eligibility and which branch becomes current.
- **After** — The guide follows the mockup by allowing either source state and requiring a different, active target. Scenarios check that a successful merge switches from the current source to the target even if cleanup fails, while a failed merge preserves the source and its review.
- **Reason** — A successful merge can leave the source worktree active if cleanup fails.
- **Files**
  - [Merging a branch](product/version-control/branches.md#merge-a-branch)
  - [Merge scenarios](specification/version-control/branch-merging.md)

### Check cancellation when retrying worktree removal

- **Category** — Missing scenario
- **Before** — The retry case ended with confirmation after a new edit.
- **After** — The scenarios identify the active source and target and distinguish committed edits from discarded work. The retry table checks that declining keeps both edits and confirming removes the worktree without another merge.
- **Reason** — A new edit requires a fresh decision about discarding work.
- **Files**
  - [Confirming a discard](specification/version-control/branch-merging.md#confirm-discarding-an-uncommitted-edit)
  - [Retrying removal](specification/version-control/branch-merging.md#retry-removal-after-a-new-edit)

### Specify the starting state for Git operations

- **Category** — Requirement clarification
- **Before** — The commit and fetch cases left other staged edits and the remote-tracking branch’s initial commit unspecified.
- **After** — The overview now names Speca and uses the branch guide’s title for its link. The commit case isolates two unstaged edits and checks which remains uncommitted, while the fetch case starts with matching local references one commit behind the remote.
- **Reason** — The initial state determines which changes appear in each history.
- **Files**
  - [Git operations](product/version-control/git-operations.md)
  - [Committing selected changes](specification/version-control/committing-changes.md)
  - [Retrieving remote commits](specification/version-control/remote-updates.md)

## Change planning

### Define the scope of the first proposal

- **Category** — Requirement clarification
- **Before** — The plan outline listed its contents separately from the user’s scope decision. The creation scenario covered one missing input at a time.
- **After** — The guide identifies the entities in scope, the Planner’s proposed file edits, and who decides whether to include outside dependencies. The creation case also covers a request missing both inputs.
- **Reason** — A dependency flagged for review can remain outside the proposed edits.
- **Files**
  - [Change planning](product/changes/planning.md)
  - [Starting a plan](specification/changes/plan-creation.md)

### Follow questions and feedback into the next proposal

- **Category** — Missing scenario
- **Before** — Review stopped at the choice of answers. The approval table started with a proposed edit.
- **After** — A scoped request can yield questions alone, with no edits or approval. The review cases trace suggested and custom answers, scope decisions, a summary revision, and an attached file comment into the next plan.
- **Reason** — Check that the Planner acts on each kind of feedback.
- **Files**
  - [Reviewing proposals](product/changes/planning.md#reviewing-proposals)
  - [Plan review scenarios](specification/changes/plan-review.md)
  - [Approval eligibility](specification/changes/plan-approval.md#check-whether-the-user-can-approve)

### Connect plan comments to their original iteration

- **Category** — Structural improvement
- **Before** — Comment behavior sat inside general review guidance. The history case omitted the draft it expected readers to inspect.
- **After** — Both scenarios link to a dedicated comments section. They specify saving an edit to a detached comment, the earlier draft and file edit, and approval as the point when the plan enters the archive.
- **Reason** — Distinguish the next response’s attachments from the read-only record of an earlier response.
- **Files**
  - [Plan comments](product/changes/planning.md#plan-comments)
  - [Plan history](product/changes/planning.md#plan-history)
  - [Editing an attachment](specification/changes/plan-comments.md)
  - [Reviewing earlier iterations](specification/changes/plan-history.md)

### Compare approval inputs with the proposal

- **Category** — Duplication removal
- **Before** — Planning repeated the input definitions, and the approval example gave no way to distinguish a dependency’s current version from its last refreshed version.
- **After** — Planning links to the shared input rules. The approval table varies one change at a time, including removal of a dependency, and distinguishes the proposal’s `v3` from the last refresh’s `v2` for an outside dependency.
- **Reason** — A reviewer can identify which versions determine whether both edits apply or planning restarts.
- **Files**
  - [Approving a plan](product/changes/planning.md#approving-a-plan)
  - [Changes since the proposal](specification/changes/plan-approval.md#detect-a-change-to-the-second-entity)

### Recheck deletions across the scope boundary

- **Category** — Missing scenario
- **Before** — The proposal listed outside references, but the approval example left the original referring file’s scope unspecified. The subtree case covered only a new descendant.
- **After** — The guide connects permitted deletions to the reference removals the user reviewed. The scenarios name both referring files, check cleanup outside scope, and compare an unchanged subtree with an edited child or a new descendant.
- **Reason** — Verify that approval covers the full reviewed impact and preserves later work when that impact changes.
- **Files**
  - [Deletion review and approval](product/changes/planning.md#change-planning)
  - [Reviewing field removal](specification/changes/plan-review.md#inspect-the-impact-of-a-deletion)
  - [Approving field removal](specification/changes/plan-approval.md#recheck-a-proposed-field-deletion)
  - [Approving subtree removal](specification/changes/plan-approval.md#recheck-a-subtree-before-deletion)

## Entity refresh

### Group refresh inputs with the edits they support

- **Category** — Structural improvement
- **Before** — A nested input list assumed a parent, and a separate section described edits. The scenario began after the agent started.
- **After** — The guide introduces direct and propagated refreshes, treats the parent as optional, and groups open comments, instructions, content, and child information with proposed changes. The scenario names the user and Refresher and cites validity and field rules.
- **Reason** — Show how a refresh starts, what the agent receives, and why an invalid entity cannot start.
- **Files**
  - [Refresh context](product/changes/entity-refresh.md#context)
  - [Refreshing an entity](specification/changes/entity-refresh.md)

### Describe the result of each attempt

- **Category** — Terminology correction
- **Before** — The guide called a single refresh an iteration and described results after approval. The success example treated a proposed correction as an edit the agent had made.
- **After** — The guide calls each Refresher run an attempt. It describes results before approval and groups failure reasons with prepared edits and unfinished checks. The scenarios link to the full guide and distinguish a proposed correction from a tax example that already meets the rate and rounding requirements.
- **Reason** — Separate what the Refresher verified from what reached the worktree.
- **Files**
  - [Refresh results](product/changes/entity-refresh.md#result)
  - [Reporting success and errors](specification/changes/refresh-results.md)

### Record versions only when approval completes

- **Category** — Requirement clarification
- **Before** — The guide recorded versions “when the refresh completes” without identifying that event for an unchanged result.
- **After** — The guide distinguishes standalone and iteration approval. Scenarios check that the old rate and recorded dependency version survive review, including when the Refresher reports success without edits. They also check inputs that change during review.
- **Reason** — Reporting success alone must not advance the versions used for freshness.
- **Files**
  - [Refresh approval](product/changes/entity-refresh.md#approval)
  - [Recorded versions](product/changes/entity-refresh.md#recorded-versions)
  - [Inputs changing during review](specification/changes/entity-refresh.md#inputs-change-during-refresh)
  - [Worktree before and after approval](specification/changes/refresh-approval.md#apply-a-valid-edit)

### Preserve feedback when a retry drops an edit

- **Category** — Inconsistency fix
- **Before** — Failure and conflict handling described comment groups separately. The retry case did not say what happened to a request satisfied only by a rejected edit.
- **After** — One rule covers reopening a group when a discarded edit or conflict resolution leaves a request unmet. The retry scenario checks that the Refresher receives the lost request and that the previous dependency version remains recorded.
- **Reason** — A user should not have to repeat feedback after a blocked approval.
- **Files**
  - [Refresh comments](product/changes/entity-refresh.md#comments)
  - [Retrying a refresh](product/changes/entity-refresh.md#retrying-a-refresh)
  - [Failed checks and blocked approvals](specification/changes/refresh-retry.md)

### Validate deletion and field changes at approval

- **Category** — Missing scenario
- **Before** — Approval lacked a deletion case with a retained reference. The rename case stopped at choosing a conflict resolution.
- **After** — The scenarios check that retaining a broken reference blocks a proposed deletion and that approving an obsolete field name fails after the file on disk changes.
- **Reason** — Confirmation and conflict resolution can still produce edits that violate the current graph or type.
- **Files**
  - [References after a proposed deletion](specification/changes/refresh-approval.md#check-references-after-a-proposed-deletion)
  - [A renamed field during review](specification/changes/refresh-approval.md#reject-a-proposal-for-a-field-that-has-since-been-renamed)

### Compare the content retained after a conflict

- **Category** — Missing scenario
- **Before** — Conflict choices checked a rate or the availability of a merge. The feedback case stopped when the next refresh received the requests.
- **After** — Separate outcomes identify the rate, example, and note retained by each choice, including manual and AI-assisted merges. The guide clarifies optional verification, and the scenarios follow reopened feedback into propagation while the dependent waits.
- **Reason** — Check both the approved file and which entity can refresh next.
- **Files**
  - [Approval conflicts](product/changes/entity-refresh.md#approval-conflicts)
  - [Resolving conflicting edits](specification/changes/refresh-conflicts.md)

## Change propagation

### Prevent duplicate refreshes

- **Category** — Requirement clarification
- **Before** — The readiness rule considered validity and freshness but omitted unfinished refreshes.
- **After** — The guide and scenarios follow the mockup’s scheduling rules. An entity waits for its own unfinished refresh or a dependency’s pending approval. Other ready entities can start.
- **Reason** — Avoid running a second attempt on the same entity or using a result still under review.
- **Files**
  - [Propagation readiness](product/changes/propagation.md)
  - [Checking the dependency chain](specification/changes/propagation-readiness.md#check-the-whole-dependency-chain)
  - [Concurrent refreshes](specification/changes/propagation-readiness.md#avoid-a-second-refresh-of-the-same-entity)

### Test readiness after a type change

- **Category** — Missing scenario
- **Before** — The readiness cases omitted an already fresh entity and the path back to readiness after adding a required field.
- **After** — The examples distinguish a parent content change, a brief edit, a new reference, and a comment. They test validity separately from freshness and follow a changed type until the user fills the missing field.
- **Reason** — An outdated entity may still need a structural repair before it can refresh.
- **Files**
  - [Affected entities](specification/changes/propagation-readiness.md#find-affected-entities)
  - [Restoring readiness](specification/changes/propagation-readiness.md#restore-readiness-after-a-type-change)

### Keep partial approvals and retries in the same iteration

- **Category** — Requirement clarification
- **Before** — Scenarios jumped from starting an iteration to finishing it, or stopped at the option to resume after a failure.
- **After** — The examples follow individual approvals and a failed test run through retry. They check that pending and applied work survives, approval waits for success, and the next iteration waits for the remaining approval.
- **Reason** — Make it possible to detect an early start or lost work during recovery.
- **Files**
  - [Running an iteration](product/changes/propagation.md#running-an-iteration)
  - [Propagation and recovery](specification/changes/change-propagation.md)

### Check who approves an iteration without edits

- **Category** — Missing scenario
- **Before** — The automatic case started with edits already applied. The manual case ended before the user approved an iteration without edits.
- **After** — The cases compare automatic and manual approval with and without edits, including mixed autonomy, and verify recorded versions. The cycle case distinguishes the initial worktree from a later failed approval.
- **Reason** — Check both the decision to request approval and what changes when it succeeds or fails.
- **Files**
  - [Iteration approval scenarios](specification/changes/iteration-approval.md)

### Distinguish completed and pending changes in history

- **Category** — Requirement clarification
- **Before** — One row listed the same information for current and completed iterations.
- **After** — Separate rows show an approved tax change from 5% to 7%, a pending invoice revision, and a receipt waiting for that revision.
- **Reason** — Reviewers can tell which change took effect and which still needs approval.
- **Files**
  - [Iteration history](specification/changes/iteration-history.md)
