# Setting agent autonomy

## Sources

- [Identity and metadata](../../product/entities/structure.md#identity-and-metadata)

## Scenarios

### Override one child’s inherited setting

**Given**

- `features` uses **Ask first**. Its children are `login` and `checkout`.
- `login` has a child, `login-spec`.
- No descendant of `features` has an autonomy override.

**When** the user sets `features` to **Act independently**

**Then**

- `login`, `checkout`, and `login-spec` inherit **Act independently**.

**When** the user sets `login` to **Ask first**

**Then**

- `login` uses **Ask first**.
- `login-spec` inherits **Ask first** from `login`.
- `features` and `checkout` continue to use **Act independently**.
