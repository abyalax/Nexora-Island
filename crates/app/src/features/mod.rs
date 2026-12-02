//! Features of the application. Each feature is a module with an `init`/`create` function that
//! `bootstrap.rs` calls; a feature that fails to start is logged and skipped, the others keep running.
//!
//! To add a feature (for example `island` or `menubar`):
//! 1. pure state/layout logic in `winshell-core`;
//! 2. Win32 calls it needs in `winshell-platform`;
//! 3. a module here that creates its window, attaches a `winshell_ui::host::Surface` and handles its messages;
//! 4. start it from `bootstrap::start_features`, add its window class to `topmost::BASE_LAYERS` and its name to
//!    `winshell_core::shared::features::START_ORDER`.

pub mod overlay;

/// Undo anything features changed outside their own windows. Called from `lifecycle::release_all`.
pub fn restore_all() {}
