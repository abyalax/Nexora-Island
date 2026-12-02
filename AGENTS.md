# Architecture & Development Guidelines

Minimal Windows desktop-shell boilerplate in Rust: Win32 access, composition host, process lifecycle. No product
features. Build your app (dynamic island, menu bar, ...) as features on top.

## Workspace crates

| Crate      | Responsibility                                                                         |
| ---------- | -------------------------------------------------------------------------------------- |
| `app`      | Entry point, lifecycle, bootstrap/wiring, hidden main window + tray, feature modules.  |
| `core`     | Pure domain logic and shared types. No UI, no OS APIs. Unit-testable on any platform.  |
| `platform` | Everything Windows-specific: Win32, shell, hooks, registry, monitors.                  |
| `ui`       | Composition host (`Compositor` + dispatcher queue) and `attach(hwnd)`.                 |

Do not add crates without a clear justification.

## Dependency rules

- `app` may depend on all crates. `platform` and `ui` may depend on `core`. `core` depends on nothing here.
- Never put Win32/COM/WinRT calls in `core`. Never put business logic in `ui` or window procedures.
- Avoid circular dependencies and avoid `Arc<Mutex<T>>` unless state truly crosses threads.

## Conventions

- Edition 2024, `rustfmt.toml` (2 spaces, 120 cols). Keep `main.rs` minimal; wiring lives in `bootstrap.rs`.
- One file < 500 lines. Use `mod.rs` for directory modules.
- Recoverable errors use `Result`; no `unwrap()`/`expect()` in production paths. Log through
  `winshell_platform::log::line(tag, detail)`.
- Anything the app changes on the system (hidden taskbar, reserved app-bar space) MUST be undone from
  `lifecycle::release_all`, which must stay idempotent.
- A feature that fails to start is logged and skipped (see `bootstrap::report`); never abort the whole app.

## Adding a feature

1. Logic in `core/src/<feature>/`; 2. OS calls in `platform/src/`; 3. window + visuals in `app/src/features/<feature>.rs`
using `Host::attach`; 4. start it in `bootstrap.rs`, add its window class to `topmost::BASE_LAYERS`, add its name to
`core::shared::features::START_ORDER`.

## Definition of done

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo check --workspace
```
