# Finding workspace references to an external entity

## Sources

- [External entities](../../product/entities/external-entities.md)

## Scenarios

### Distinguish targets with the same name

**Given**

- Workspace entities `A` and `B` refer to external entity `X`.
- Workspace entity `C` refers to a different external entity with the same name as `X`.
- External entity `Y` also refers to `X`.

**When** the user searches the workspace for references to `X`

**Then**

- The results include only `A` and `B`.

**When** the user follows the result for `B`

**Then**

- `B` opens with its reference to `X`.
