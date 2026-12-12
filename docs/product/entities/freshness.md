# Entity freshness

An entity is outdated if any of the following apply.

- Its [brief](brief.md) is out of date.
- Its current [dependencies](dependencies.md) differ from those used in its last completed [refresh](../changes/entity-refresh.md#dependency-versions). Speca compares the referenced entities or fields and their version IDs.
- It has at least one [unaddressed comment](../changes/entity-refresh.md#comments).

Otherwise, the entity is fresh.
