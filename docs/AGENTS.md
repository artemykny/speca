# Documentation guidelines

- Define concepts, capabilities, and business rules in `product/`.
- Write workflows and expected outcomes as [acceptance scenarios](specification/README.md#specification-schema) in `specification/`. Link each capability to the product rules it exercises.
- When writing or reviewing specifications, leave `product/` unchanged unless it omits or contradicts a rule the user has confirmed. Make the smallest necessary correction and preserve the surrounding wording and structure.
- Keep interactions, layouts, navigation controls, and labels in `design/`.
- Explain implementation choices and component responsibilities in `architecture/`.
