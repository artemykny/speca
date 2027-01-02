# Storyboard design rules

Treat the native GPUI Storyboard as a design reference. A reviewer should be able to inspect a design without knowing the application workflow that produces it.

## Choose the right section

| Section | What belongs here |
| --- | --- |
| Foundations | Shared design primitives such as colors, typography, spacing and icons. |
| Components | Reusable controls independent of the app, such as buttons, inputs and tabs. |
| Views | Application-specific parts, including layouts with replaceable content. |
| Screens | A small selection of complete application windows. |
| Scenarios | Actions and outcomes a reviewer can explore within one view. |

Group related views by their visual responsibility. Keep the hierarchy shallow. Avoid groups with one story unless they help reviewers find it.

## Decide between a story, a case and a control

Start with the smallest component or view that displays the difference. Check existing stories before adding one.

- Give a **story** one visual purpose. Extract a part when reviewers can assess its design independently. Keep incidental wrappers inside the parent.
- Use a **case** for a distinct visual state or arrangement. For example, an empty list and a populated list belong to the same story.
- Use a **control** for a property reviewers can vary independently, such as button size or selection.

Merge examples that differ only by sample data, entity type or previous actions. Two entity types that share a form can share a story. A specialized renderer deserves its own story when it introduces a distinct design, such as a source editor with a line-number gutter.

## Keep scenario layouts consistent

Choose the smallest view that covers every step. For example, show only the sidebar when activating a branch. Split a task when it moves to another view.

Keep the same layout throughout, even when a step needs the full window. Anchor local menus and popovers to their controls. For a window-level dialog, use the app layout with placeholders for unrelated regions.

## Show the selected state immediately

- Supply small, fixed samples with realistic names and content that make sense without domain knowledge.
- Make every state directly selectable. An open dialog case should start with the dialog visible. A loading case should remain visible until the reviewer changes it.
- Limit preview interactions to local control behavior and inspection, such as hover, keyboard focus, scrolling and resizing. Preserve Storyboard's controls, theme, sizing and review tools.
- Keep application actions disconnected. A button can look enabled without navigating, saving, installing, running Git commands or sending a message. In a scenario, use Storyboard choices to switch between prepared states.

## Build views from smaller parts

Share the app's presentation code. If a view needs a workspace session to render, separate the values it displays from the logic that obtains or changes them. Pass those values directly from the preview. Keep business logic and service clients in the app.

Build each view from components and smaller views that can render outside the full window. Give replaceable content explicit slots. The parent owns placement, spacing and sizing. Each child owns its contents and can expose slots of its own.

### Structure / Composed

Register a slotted view once. Keep the [mode selector](README.md#run-the-native-storyboard) independent of cases. Change only the content passed to the slots.

- **Structure** uses shared, labeled placeholders for the current view’s immediate slots. Keep its own controls and boundaries visible. Inspect a child’s slots in the child’s story.
- **Composed** fills the slots with representative components and child views. Use enough content to demonstrate how the parts fit.

Switching modes must preserve the selected case, controls, theme and preview size. Support inspection and comparison in both modes.

## Add screens selectively

Add a screen only when seeing the whole window explains a distinct application context. Prefer one representative composition per screen. Keep individual dialogs, errors and workflow steps in their owning components or views.

Assemble screens from existing layouts and views with minimal additional presentation code. Always show screens fully composed, without placeholders or a mode toggle. Use consistent data across the window so related selections, labels and details agree.

## Verify the change

Test a preview by selecting the case directly and checking its first frame. Reset it and verify that it returns to the same initial state. For views with slots, check that switching modes preserves the layout at the same preview size.

When removing a workflow from a preview, preserve the app’s handlers and the tests that exercise them.
