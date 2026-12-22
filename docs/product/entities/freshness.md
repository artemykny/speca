# Entity freshness

New workspace entities stay outdated until their first completed [refresh](../changes/refresh.md#result). For entities imported during workspace setup or package installation, Speca uses their initial brief and dependency versions as the baseline until the first refresh completes.

An entity with a baseline is outdated if any of the following apply.

- Its [brief](brief.md) fields or their version IDs differ from the baseline.
- Its current [dependencies](dependencies.md) differ from the baseline. Speca compares the referenced entities or fields and their current version IDs, including those of [external entities](external-entities.md).
- It has at least one [unaddressed comment](../changes/refresh.md#comments).

Otherwise, the entity is fresh.
