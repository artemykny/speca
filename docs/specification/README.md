# Specification

Use one Markdown file per capability. Keep all outcomes of the same action together. Split actions that a reviewer can verify independently, even when they share a product page.

- [Workspace](workspace/) covers setup, navigation, editing, and sessions.
- [Version control](version-control/) covers repositories, branches, and Git operations.
- [Entities](entities/) covers content, versions, dependencies, and agent access.
- [Entity types](entity-types/) covers type definitions, fields, and packages.
- [Changes](changes/) covers planning, refresh, and propagation.

## Specification schema

Use these fields in order.

| Markdown field | How often | Content |
| --- | --- | --- |
| `# <Capability>` | Once per file | The action and its scope. |
| `## Sources` | Once per file | One or more links to the product sections that define the requirements. |
| `## Scenarios` | Once per file | One or more acceptance scenarios. |
| `### <Scenario name>` | Once per scenario | A unique name for the case under review. |
| `**Given**` | Optional, once per scenario | A list of starting conditions that affect the outcome. |
| `**When**` | Once per step | A single action by a named actor or a triggering event. |
| `**Then**` | Once per step | Observable results, including side effects and anything that must stay unchanged. |

Each scenario contains one or more **When** and **Then** pairs. Repeat the pair for actions that build on earlier results. Start a new scenario for a different sequence.

Under **Then**, use one bullet per result. When the same action has different outcomes depending on the inputs, use a decision table. Give each input combination its own row and put the expected result in the last column.

Cover every requirement, including documented failures and boundaries. Resolve unclear outcomes in the product documentation first.
