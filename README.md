# winshell

Minimal Rust boilerplate for Windows shell-style apps (dynamic island, menu bar, docks, overlays). It keeps only
the low-level plumbing; there is no product UI. Rename placeholder winshell with real implement apps anme

Derived from [Nexora-Desktop](https://github.com/abyalax/Nexora-Desktop) (commit `c37ecd4`).

## What you get

| Area                     | Where                                       | What it does                                                                                  |
| ------------------------ | ------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Composition host         | `crates/ui/src/host.rs`                     | `Host::new()` (Compositor + dispatcher queue), `host.attach(hwnd, size)` -> visual tree       |
| Lifecycle                | `crates/app/src/lifecycle.rs`               | panic hook, Ctrl-C/console-close handler, `ExitGuard`, idempotent `release_all`, `shutdown`   |
| Bootstrap                | `crates/app/src/bootstrap.rs`               | fixed start order, per-feature failure isolation, `WINSHELL_FAIL_FEATURE` to test it          |
| Single instance          | `crates/app/src/startup/single_instance.rs` | named mutex + wake event; a second launch pokes the first                                     |
| Hidden main window       | `crates/app/src/mainwin.rs`                 | tray icon + menu, `TaskbarCreated`, `WM_DISPLAYCHANGE`, `WM_ENDSESSION`, `--exit-after` timer |
| App bar                  | `crates/platform/src/shell/appbar.rs`       | reserve a strip at the top/bottom screen edge (`reserve_top`, `reserve_bottom`, `release`)    |
| Taskbar hide / restore   | `crates/platform/src/shell/taskbar.rs`      | park the Windows taskbar, restore on any exit, crash recovery via marker file                 |
| Window events            | `crates/platform/src/wins/tracker.rs`       | WinEvent hooks: foreground, move/size, minimize, create/destroy                               |
| Z-order keeper           | `crates/app/src/topmost.rs`                 | re-raises your topmost windows in a fixed order after other apps go topmost                   |
| Low-level input          | `crates/platform/src/{input,keys}.rs`       | `WH_MOUSE_LL` click-outside dismissal, `SendInput` chords                                     |
| Monitors, autostart, log | `platform/src/{monitors,startup,log}.rs`    | display inventory + work areas, HKCU `Run` entry, rotating file log                           |
| Example surface          | `crates/app/src/features/overlay.rs`        | topmost, non-activating pill at top-centre; replace with your island / bar                    |

## Run (Windows)

```powershell
cargo run -p winshell-app
cargo run -p winshell-app -- --exit-after 10     # quit by itself, smoke test
cargo run -p winshell-app -- --hide-taskbar      # hide the Windows taskbar (restored on exit)
cargo run -p winshell-app -- --restore-taskbar   # undo a taskbar left hidden by a killed run
```

Right-click the tray icon for the menu. Config and log live in `%APPDATA%\winshell` (override with
`WINSHELL_CONFIG_DIR`).

## Lifecycle

```
main -> bootstrap::run
  DPI awareness -> log -> single instance -> recover leftover taskbar -> safety nets (panic/ctrl/ExitGuard)
  -> COM -> Host -> main window + tray -> features (overlay, topmost) -> taskbar policy -> message loop
exit: WM_DESTROY / panic / Ctrl-C / WM_ENDSESSION / drop -> lifecycle::release_all -> TerminateProcess
```

Known limit: there is no watchdog process. A hard kill leaves the taskbar hidden until the next start (or
`--restore-taskbar`).

## Building the dynamic island / menu bar

- Top-centre pill: start from `features/overlay.rs` (placement, sprite + rounded clip, no-activate, click handling).
- Menu bar: same pattern, create the window at the top edge and call `appbar::reserve_top(hwnd, screen_w, strip_h)`.
  Add its class name to `topmost::BASE_LAYERS`. `appbar::release()` is already called by `release_all`.
- Active window / app title: install a callback with `tracker::install` and read `tracker::external_foreground()`.
- Pure layout/state logic goes to `crates/core` so it can be tested on Linux/CI.

## Checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

`cargo check --workspace --target x86_64-pc-windows-gnu` also works from Linux/macOS for compile-only validation.

## Renaming

Package prefix is `winshell` (crates, binary, window classes `WinShell*`, env vars `WINSHELL_*`). Rename with a
global search/replace on `winshell`/`WinShell`/`WINSHELL`.

## Dynamic Island rewrite

This instance of `winshell` is the boilerplate for a from-scratch Rust rewrite of a large Windhawk mod
(`Dynamic Island for Windows`). The rewrite proceeds one small patch at a time - see
[`docs/todo/dynamic-island-rewrite.md`](docs/todo/dynamic-island-rewrite.md) for the full patch plan,
priority order, and per-patch Windows API pointers. First patch landed:
`crates/core/src/shared/island/` (settings schema, theme table, clock-face logic, placement math -
pure, unit-tested, no window yet).
