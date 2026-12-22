# Following external references

## Sources

- [External entities](../../product/entities/external-entities.md)
- [Entity dependencies](../../product/entities/dependencies.md)
- [Entity structure](../../product/entities/structure.md)
- [Branch activation](../../product/version-control/branches.md#activation)

## Scenarios

### Distinguish read-only entities on the default branch

**Given**

- On the default branch, workspace entity `A` depends on workspace entity `B` at `v3` and external entity `X` at `v1`.

**When** the user follows a reference from `A`

**Then**

- The target opens in a read-only tab.
- `X` stays outside the workspace tree.
- The references to `B` and `X` retain their recorded version IDs.

| Target | Details available |
| --- | --- |
| `B` | Version `v3`, brief, freshness status, and agent autonomy setting. |
| `X` | Version `v1` and the external source. |

### Follow references from a specific version

**Given**

- On the selected branch, a workspace entity refers to version `v1` of external entity `X`.
- The source also offers `v2`. Only `v1` contains a reference to external entity `Y`.

**When** the user follows the reference to `X`

**Then**

- Speca identifies `v1` as the source version.
- The content includes the reference to `Y`.

**When** the user copies the content of `X`

**Then**

- The clipboard contains the content of `v1`.

**When** the user follows the reference to `Y`

**Then**

- `Y` opens with its own content and source.
