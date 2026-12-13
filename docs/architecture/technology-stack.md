# Technology stack

[**Rust**](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html) is the implementation language for the desktop application. The editor, agent integration, and validation code can exchange the same typed edits and errors.

[**Cargo**](https://doc.rust-lang.org/cargo/reference/workspaces.html) builds the executable and library crates in one workspace with a shared lockfile. Separate crates make the direction of dependencies explicit.

[**GPUI**](https://gpui.rs/docs/) renders the views and manages shared application state. Its foreground and background executors let the application run expensive work while the window continues to handle input.

## Crate dependencies

| Crate group | May depend on |
| --- | --- |
| Views | GPUI, application models, and domain types |
| Application models | GPUI, domain logic, infrastructure, and the plugin bridge |
| Plugin bridge | GPUI, the plugin protocol, and runtime libraries |
| Plugin protocol | GPUI, `embedded_gpui` interfaces, and serialization libraries |
| Infrastructure | Domain types and libraries for external systems |
| Domain logic | Plain Rust libraries independent of GPUI and I/O |

The domain takes data as input and returns decisions or errors. This lets a test exercise the same validation code as the desktop application with an in-memory graph and a set of edits.
