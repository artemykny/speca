# Specification

Write one Markdown specification per capability.

## Format

```markdown
# <Capability> specification

**Source:**
- [<Product documentation title>](<relative path>)
- [<Product documentation title>](<relative path>)

## Purpose

<Briefly describe the capability and its scope.>

## Requirements

### Requirement: <Behavior name>

<Actor> SHALL <behavior>.

#### Scenario: <Case name>

- **GIVEN** <starting state>
- **AND** <additional state>
- **WHEN** <action or event>
- **THEN** <expected outcome>
- **AND** <additional outcome>
```

## Writing rules

- Give each requirement a unique name within the file. State one observable behavior using `SHALL` or `MUST`. Requirements may restate behavior from product documentation.
- Give each requirement at least one testable scenario. Use concrete inputs and outcomes. Cover relevant success, failure, and boundary cases.
- Include `WHEN` and `THEN` in every scenario. Use `GIVEN` when the starting state matters and `AND` to continue the preceding step type.
