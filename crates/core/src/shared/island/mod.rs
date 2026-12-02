//! Dynamic Island: pure domain logic shared by every Idle-View feature in `winshell-app`.
//!
//! Ported (Phase 1 - see `docs/island-port-roadmap.md`) from the original Windhawk mod
//! `local@dynamic-island-for-windows.wh.cpp`'s settings schema, theme table, and idle dashboard
//! (clock + battery + pagination dots). Everything here is OS-free and unit-tested; the Win32/WinRT
//! side lives in `winshell-platform` and `winshell-app::features::island`.

pub mod clock;
pub mod placement;
pub mod settings;
pub mod theme;
