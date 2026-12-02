# Architecture

Four crates, one direction of dependency: `app` → `ui` / `platform` → `core`.

- **`windshell-core`** has no OS dependency. It holds the search model (`launchpad::windshell`: modes, actions, quick
  keys, ranking), query parsing and calculator (`launchpad::search`), app categories, the IPC wire format
  (`launchpad::quick_ipc`), icon styling, built-in symbols and the settings file format (`settings`). Everything here is
  unit-tested with `cargo test -p windshell-core`.
- **`windshell-platform`** wraps Win32: app index (`apps`), file search (`filesearch`), icons (`icons`, `iconpack`,
  `wic`), text rendering (`text`), clipboard history (`clipboard`), launching (`launch`), recent files (`recent`),
  system queries (`sys`) and logging (`log`).
- **`windshell-ui`** hosts a `Windows.UI.Composition` compositor (`host`), draws with Direct2D (`gfx`) and provides the
  glass panel (`glass`).
- **`nexora-windshell`** (`crates/app`) is the executable. `main.rs` owns the single-instance mutex and the message
  loop. `windshell/` is the panel. `prefs.rs` keeps the current settings and re-reads `settings.cfg` each time the panel
  opens. `client.rs` forwards a command from a second launch to the running instance.

## Process model

One process per config directory (mutex `Local\Nexorawindshell<suffix>`). A second launch with `--toggle`, `--mode`,
`--reload` or `--quit` posts a `WM_APP + 90` message to the message-only window `windshellCtl` of the running instance.
With `--parent <pid>` the process exits when that process ends.
