# Entity and content field deletion

Only an entity’s parent can delete it. Speca deletes the entity and all its descendants in one operation.

By default, Speca removes references to every deleted entity and its content fields. When deleting a single content field, Speca removes only references to that field.

[Plan approval](../changes/plan.md#approval) confirms the proposed deletions. Outside a plan, Speca asks the user to confirm and lets them keep affected references [unresolved](validity.md#graph-constraints).

Speca skips this prompt when an agent deletes an entity and its parent’s [agent autonomy](agent-autonomy.md) is **Act independently**.
