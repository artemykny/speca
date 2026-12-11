# Asking questions about the project

## Sources

- [Agent engine](../../product/agents/README.md)
- [Agent roles](../../product/agents/roles.md)

## Scenarios

### Locate a constraint

**Given**

- The `checkout` brief requires a tax estimate before payment.

**When** the user asks the Explorer agent when to show estimated tax

**Then**

- The Explorer uses OpenAI Codex to answer that the estimate belongs before payment.
