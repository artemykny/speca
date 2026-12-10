# Branch switching specification

**Source:**
- [Branch context](../product/version-control/branch-context.md#branch-context)

## Purpose

Help users pick up their work when switching between active branches.

## Requirements

### Requirement: Switch between active branches

Speca SHALL save the previous branch’s open tabs and restore the selected branch’s saved tabs when the user switches between active branches.

#### Scenario: Switch to a branch with saved tabs

- **GIVEN** `main` is active and selected with the `Product brief` tab open
- **AND** `checkout` is active with the `Checkout design` tab in its saved context
- **WHEN** the user switches to `checkout`
- **THEN** Speca saves the `Product brief` tab in the context for `main`
- **AND** Speca restores the `Checkout design` tab for `checkout`
