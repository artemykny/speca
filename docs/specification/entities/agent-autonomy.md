# Setting agent autonomy

## Sources

- [Identity and metadata](../../product/entities/structure.md#identity-and-metadata)

## Scenarios

### Override one child’s inherited setting

**Given**

- `features` uses **Act independently**. Its children `login` and `checkout` have no explicit settings.

**When** the user sets `login` to **Ask first**

**Then**

- `login` uses **Ask first**.
- `checkout` continues to use **Act independently**.
